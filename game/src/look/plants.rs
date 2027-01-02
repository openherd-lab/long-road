//! Trees, bushes, rocks and grass. Within `NEAR` metres they're meshes that sway and cast shadows;
//! further off, one picture each (`far.wesl`), all of a slab's in one mesh. The pictures are of the
//! same meshes, lit the same way (`crown.wesl`), and one dissolves into the other.
//!
//! `tools/plant.py` makes both from scanned trees.

mod grow;
mod lap;
mod leaves;
mod mow;
mod near;
mod pace;
mod sprays;
mod steps;

pub use mow::meadow;
pub use pace::Pace;
pub use road::noise::unit;

use self::leaves::{Model, Sheet, boulder, plant_mesh};
use self::sprays::Sprays;
use super::{
    blades::many,
    ground::{Built, GroundMaterial, Skins},
    photo,
    weather::{Lit, Live},
};
use crate::{beside::asset, quality::Quality};
use bevy::platform::collections::HashMap;
use bevy::{
    asset::embedded_asset,
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, ShaderType, SpecializedMeshPipelineError,
    },
    shader::{ShaderRef, load_shader_library},
};

pub struct PlantsPlugin;

impl Plugin for PlantsPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "plants.wesl");
        embedded_asset!(app, "plants_shadow.wesl");
        embedded_asset!(app, "far.wesl");
        load_shader_library!(app, "crown.wesl");
        app.add_plugins((
            MaterialPlugin::<Lit<Leaves>>::default(),
            MaterialPlugin::<Lit<Far>>::default(),
        ))
        .init_resource::<Garden>()
        .init_resource::<Branches>()
        .add_systems(Startup, load.after(super::ground::load))
        .add_systems(PostStartup, lap::plan)
        .add_systems(
            Update,
            (
                further.run_if(resource_changed::<Quality>),
                grow::grow.run_if(crate::world::on_the_long_road),
                lap::grow_up,
                near::come_near,
                mow::mow.run_if(mow::wanted),
            )
                .chain()
                .after(Built),
        );
    }
}

/// See crown.wesl.
#[derive(ShaderType, Clone, Default)]
struct Form {
    leaf: Vec4,
    crown: Vec4,
    far: Vec4,
}

/// Seen from both sides, and the shader says which samples they cover: `samples` in crown.wesl.
fn as_leaves(descriptor: &mut RenderPipelineDescriptor) {
    descriptor.primitive.cull_mode = None;
    descriptor.multisample.alpha_to_coverage_enabled = false;
    // Bevy's own word for this, MULTISAMPLED, only comes with a prepass.
    if descriptor.multisample.count > 1
        && let Some(fragment) = &mut descriptor.fragment
    {
        fragment.shader_defs.push("FOUR_SAMPLES".into());
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct Leaves {
    #[texture(0)]
    #[sampler(1)]
    photo: Handle<Image>,
    #[uniform(2)]
    form: Form,
    /// Which way each leaf looks, and how much light comes through it. Grass has none.
    #[texture(3)]
    relief: Option<Handle<Image>>,
    /// What's laid over its wood: a linear quarter leaves that as it is.
    #[texture(4)]
    #[sampler(5)]
    bark: Option<Handle<Image>>,
    /// Where there's leaf in the photo, for the shadows.
    #[texture(6)]
    outline: Handle<Image>,
}

impl Material for Leaves {
    fn vertex_shader() -> ShaderRef {
        "embedded://long_detour/look/plants.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://long_detour/look/plants.wesl".into()
    }
    fn prepass_fragment_shader() -> ShaderRef {
        "embedded://long_detour/look/plants_shadow.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::AlphaToCoverage
    }
    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        as_leaves(descriptor);
        Ok(())
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct Far {
    #[texture(0)]
    #[sampler(1)]
    photo: Handle<Image>,
    #[uniform(2)]
    form: Form,
    /// How far each point of it is towards us, how open to the sky, and whether it's wood.
    #[texture(3)]
    deep: Handle<Image>,
}

impl Material for Far {
    fn vertex_shader() -> ShaderRef {
        "embedded://long_detour/look/far.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://long_detour/look/far.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::AlphaToCoverage
    }
    fn enable_shadows() -> bool {
        false
    }
    fn enable_prepass() -> bool {
        false
    }
    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        as_leaves(descriptor);
        Ok(())
    }
}

/// One scanned plant.
struct Species {
    mesh: Handle<Mesh>,
    shadow: Handle<Mesh>,
    distant: Handle<Mesh>,
    near: Handle<Lit<Leaves>>,
    far: Handle<Lit<Far>>,
    /// Half its width or height, whichever is more.
    half: f32,
    /// Times this it's the size `Prop::scale` means by 1.
    size: f32,
    reach: f32,
}

impl Species {
    /// Its mesh near by, 0, from further off, or from far off, 2.
    fn seen(&self, level: usize) -> Handle<Mesh> {
        [&self.mesh, &self.shadow, &self.distant][level].clone()
    }
}

const PINE: usize = 0;
/// The one with a bare trunk.
const FIR: usize = 1;
/// A young fir.
const YOUNG: usize = 3;
const OAK: usize = 4;
/// An old pine, as broad as it's tall.
const OLD_PINE: usize = 6;
const BUSH: usize = 7;
const ROCK: usize = 9;
/// Trees are meshes up to here; it has to be within the shadow map.
const NEAR: f32 = 50.0;

/// How much further than `Plant::reach` plants have all their branches.
#[derive(Resource, Default)]
pub struct Branches(pub f32);

#[derive(Resource)]
struct Nursery {
    species: Vec<Species>,
    rocks: Vec<Handle<Mesh>>,
    rock: Handle<Lit<GroundMaterial>>,
    grass: Handle<Lit<Leaves>>,
}

struct Plant {
    species: usize,
    at: Transform,
    reach: f32,
    tag: u32,
}

impl Plant {
    /// How far off it's there as a mesh. Rocks have no far picture, so for them it's always the same.
    fn reach(&self, further: f32) -> f32 {
        if self.species < ROCK {
            self.reach * further
        } else {
            self.reach
        }
    }
}

#[derive(Resource, Default)]
struct Garden {
    /// What stands in each, and the far pictures of it by species.
    slabs: HashMap<i32, (Vec<Plant>, Vec<Sheet>)>,
    /// The far pictures as they're drawn, several slabs together.
    far: HashMap<i32, Vec<Entity>>,
    /// And whether it's the light model.
    near: HashMap<(i32, usize), near::Near>,
    /// `Has::grass` as it was sown.
    sown: f32,
    /// Grass, by stretch of road.
    mown: HashMap<i32, Vec<Entity>>,
}

/// Its sprays' name and photograph, its model, its far pictures, how deep they are, and the sprays' relief.
type Files = (
    &'static str,
    &'static [u8],
    &'static [u8],
    &'static [u8],
    &'static [u8],
    &'static [u8],
);

macro_rules! plant {
    ($name:literal, $sprays:literal) => {
        (
            $sprays,
            asset!(concat!("plants/", $sprays, ".webp")),
            asset!(concat!("plants/", $name, ".bin")),
            asset!(concat!("plants/", $name, "-far.webp")),
            asset!(concat!("plants/", $name, "-deep.webp")),
            asset!(concat!("plants/", $sprays, "-n.webp")),
        )
    };
}

/// Its model and the photograph of its sprays, size, how far it's a mesh, how much light its leaves let through:
/// thick needles next to none, or a fir against the sun glows like a beech.
fn kinds() -> [(Files, f32, f32, f32); 9] {
    [
        (plant!("pine", "pine"), 0.8, NEAR, 0.14),
        (plant!("fir", "fir"), 1.65, NEAR, 0.14),
        (plant!("fir2", "fir"), 2.1, NEAR, 0.14),
        (plant!("young", "fir"), 1.0, NEAR, 0.18),
        (plant!("birch2", "birch2"), 0.86, NEAR, 0.34),
        (plant!("birch", "birch"), 0.82, NEAR, 0.34),
        (plant!("pine2", "pine2"), 0.8, NEAR, 0.14),
        (plant!("shrub", "shrub"), 1.15, 42.0, 0.60),
        (plant!("scrub", "scrub"), 1.9, 42.0, 0.45),
    ]
}

fn load(
    mut commands: Commands,
    skins: Res<Skins>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut leaves: ResMut<Assets<Lit<Leaves>>>,
    mut fars: ResMut<Assets<Lit<Far>>>,
    live: Res<Live>,
) {
    let barks = barks(&mut images);
    let mut sprays = vec![];
    let species = kinds()
        .into_iter()
        .enumerate()
        .map(
            |(i, ((name, webp, bin, far, deep, relief), size, reach, through))| {
                let of = Sprays::shared(&mut sprays, name, webp, relief, &mut images);
                let Model {
                    mesh,
                    shadow,
                    distant,
                    shape,
                } = plant_mesh(bin, i < BUSH);
                let (image, far_pixels) = photo::atlas(far, photo::Tiles::plain(4, 4));
                let kind = if i < BUSH { 0.0 } else { 0.25 };
                let form = Form {
                    leaf: Vec4::new(through, of.pixels.x, of.pixels.y, kind),
                    crown: shape.crown.extend(shape.tall),
                    far: Vec4::new(shape.wide, reach, far_pixels.x, far_pixels.y),
                };
                Species {
                    mesh: meshes.add(mesh),
                    shadow: meshes.add(shadow),
                    distant: meshes.add(distant),
                    near: leaves.add(live.lit(Leaves {
                        photo: of.photo,
                        outline: of.outline,
                        form: form.clone(),
                        relief: Some(of.relief),
                        bark: Some(barks[usize::from((OAK..OLD_PINE).contains(&i))].clone()),
                    })),
                    far: fars.add(live.lit(Far {
                        photo: images.add(image),
                        deep: images.add(photo::numbers(deep, photo::Tiles::plain(4, 4))),
                        form,
                    })),
                    half: shape.wide.max(shape.tall * 0.5),
                    size,
                    reach,
                }
            },
        )
        .collect();
    commands.insert_resource(Nursery {
        species,
        rocks: (0..3).map(|i| meshes.add(boulder(i))).collect(),
        rock: skins.land.clone(),
        grass: leaves.add(live.lit(grass(&mut images))),
    });
}

/// A conifer's, and a birch's.
fn barks(images: &mut Assets<Image>) -> [Handle<Image>; 2] {
    [
        asset!("plants/conifer-bark.webp"),
        asset!("plants/birch-bark.webp"),
    ]
    .map(|webp| images.add(photo::repeating(webp)))
}

fn grass(images: &mut Assets<Image>) -> Leaves {
    let (image, pixels) = photo::atlas(asset!("plants/grass.webp"), photo::Tiles::plain(4, 1));
    Leaves {
        outline: images.add(photo::outline(&image)),
        photo: images.add(image),
        form: Form {
            leaf: Vec4::new(0.62, pixels.x, pixels.y, 1.0),
            ..default()
        },
        relief: None,
        bark: None,
    }
}

/// How far trees have all their branches, and how much grass grows, in this setting.
fn further(
    mut commands: Commands,
    quality: Res<Quality>,
    mut branches: ResMut<Branches>,
    mut garden: ResMut<Garden>,
    (nursery, mut leaves): (Res<Nursery>, ResMut<Assets<Lit<Leaves>>>),
) {
    let has = quality.has();
    if let Some(mut grass) = leaves.get_mut(&nursery.grass) {
        grass.base.form.crown.x = f32::from(u8::from(many(*quality) > 0.0));
    }
    let asked = [("near35", 0.7), ("branches0", 0.02), ("branches2", 2.0)];
    let asked = asked.iter().find(|(word, _)| super::leaves_out(word));
    branches.0 = asked.map_or(has.branches, |&(_, by)| by);
    if garden.sown != has.grass {
        garden.sown = has.grass;
        // It's sown anew.
        for (_, grass) in garden.mown.drain() {
            grass.iter().for_each(|&e| commands.entity(e).despawn());
        }
    }
}
