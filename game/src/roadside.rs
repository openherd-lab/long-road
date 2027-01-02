//! What stands at the roadside: the mile's sign, bend signs, posts, cones, guard rails and the bench.
//! `crates/road` says where; here is how they look. What stands fast is two meshes for
//! each mile; what a car knocks over is in `knocked.rs`.

mod kinds;
mod knocked;
mod lighthouse;
mod parts;
mod sheet;
mod things;
mod turnoff;

use self::{
    knocked::{KnockedPlugin, Looks},
    sheet::{Drawing, SHEET},
};
pub use self::{
    lighthouse::{LAMP, PANE, WINDOWS, on_wall},
    parts::Parts,
};
use crate::{
    drive::{Drive, DriveSet},
    world::{TheRoad, on_the_long_road},
};
use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use road::{Kind, Placed};

fn build(mile: &Placed) -> (Mesh, Mesh) {
    let (mut solid, mut faces) = (Parts::default(), Parts::default());
    for line in mile.rail_lines() {
        let middle = mile.origin + line[line.len() / 2];
        // `rail_lines` run along the road: which side of it are they on?
        let lateral = mile.lateral(middle.x, middle.z);
        things::reflectors(&mut solid, &line, lateral.signum());
    }
    for prop in mile.props() {
        let place =
            Transform::from_translation(prop.pos).with_rotation(Quat::from_rotation_y(prop.yaw));
        let (solid, faces) = (&mut solid, &mut faces);
        match prop.kind {
            Kind::Lighthouse => lighthouse::tower(solid, place),
            Kind::MileSign => things::mile_sign(solid, faces, place),
            Kind::Bench => {
                // It looks out over the edge, away from the road.
                let at = prop.pos + mile.origin;
                let left = mile.lateral(at.x, at.z) < 0.0;
                things::bench(solid, place, if left { 1.0 } else { -1.0 });
            }
            // They can be knocked over: knocked.rs.
            Kind::BendLeft
            | Kind::BendRight
            | Kind::ChevronLeft
            | Kind::ChevronRight
            | Kind::Post
            | Kind::Detour
            | Kind::Cone => {}
            // cafe.rs.
            Kind::Cafe => {}
            // Plants and rocks are drawn in plants.rs.
            Kind::Pine | Kind::Broadleaf | Kind::Bush | Kind::Rock => {}
        }
    }
    (solid.mesh(), faces.mesh())
}

/// A square picture of signs, `size` pixels wide, with every smaller size behind it.
fn picture(bytes: Vec<u8>, levels: u32, size: usize) -> Image {
    let mut sheet = Image::new_uninit(
        Extent3d {
            width: size as u32,
            height: size as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    sheet.data = Some(bytes);
    sheet.texture_descriptor.mip_level_count = levels;
    sheet.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::ClampToEdge,
        address_mode_v: ImageAddressMode::ClampToEdge,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: 8,
        ..default()
    });
    sheet
}

/// Reflective sheeting: the low sun is ahead, so faces are in shade, and it sends the bright sky
/// behind the driver back.
fn sheeting(sheet: Handle<Image>) -> StandardMaterial {
    StandardMaterial {
        base_color_texture: Some(sheet.clone()),
        emissive: LinearRgba::gray(0.12),
        emissive_texture: Some(sheet),
        perceptual_roughness: 0.5,
        ..default()
    }
}

/// Posts, boards and whatever else is painted or bare.
fn solid_look() -> StandardMaterial {
    StandardMaterial {
        perceptual_roughness: 0.62,
        reflectance: 0.4,
        cull_mode: None,
        double_sided: true,
        ..default()
    }
}

/// Spawns one mile's roadside, as children of the returned entity.
fn spawn(
    commands: &mut Commands,
    mile: &Placed,
    (bytes, levels): (Vec<u8>, u32),
    meshes: &mut Assets<Mesh>,
    images: &mut Assets<Image>,
    materials: &mut Assets<StandardMaterial>,
    looks: &mut Option<Looks>,
) -> Entity {
    let (solid, faces) = build(mile);
    let sheet = materials.add(sheeting(images.add(picture(bytes, levels, SHEET))));
    let looks = looks.get_or_insert_with(|| Looks::new(meshes, materials));
    commands
        .spawn((
            Name::new(format!("Roadside of {}", mile.mile.name)),
            Transform::from_translation(mile.origin),
            Visibility::default(),
        ))
        .with_children(|here| {
            here.spawn((
                Mesh3d(meshes.add(solid)),
                MeshMaterial3d(materials.add(solid_look())),
            ));
            here.spawn((Mesh3d(meshes.add(faces)), MeshMaterial3d(sheet.clone())));
            looks.put_up(here, mile, &sheet);
        })
        .id()
}

pub struct RoadsidePlugin;

impl Plugin for RoadsidePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(KnockedPlugin)
            .add_systems(PostStartup, turnoff::put_up)
            .add_systems(Update, keep_near.after(DriveSet).run_if(on_the_long_road));
    }
}

/// The miles that stand there, and the next one on its way.
#[derive(Default)]
struct Near {
    there: Vec<(i64, Entity)>,
    work: Option<(i64, Drawing)>,
}

/// Has the miles the car can see, and drops the others.
fn keep_near(
    mut commands: Commands,
    drive: Res<Drive>,
    road: Res<TheRoad>,
    (mut near, mut looks): (Local<Near>, Local<Option<Looks>>),
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Near { there, work } = &mut *near;
    let wanted = road.0.index_at(drive.s - 300.0)..=road.0.index_at(drive.s + 900.0);
    there.retain(|&(index, entity)| {
        let keep = wanted.contains(&index);
        if !keep {
            commands.entity(entity).despawn();
        }
        keep
    });
    // Where it starts, everything stands there at once; later there's time, 900 m of it.
    let hurry = there.is_empty() && !drive.is_gone(&road);
    for index in wanted {
        if there.iter().any(|t| t.0 == index) {
            continue;
        }
        let mile = road.0.placed(index);
        let begun = work.take().filter(|w| w.0 == index).map(|w| w.1);
        let mut signs = begun.unwrap_or_else(Drawing::new);
        while !signs.done() {
            signs.step(&mile.mile.name, &mile.mile.by);
            if !hurry {
                *work = Some((index, signs));
                return;
            }
        }
        let (meshes, images, materials) = (&mut meshes, &mut images, &mut materials);
        let entity = spawn(
            &mut commands,
            &mile,
            signs.finish(),
            meshes,
            images,
            materials,
            &mut looks,
        );
        there.push((index, entity));
    }
}
