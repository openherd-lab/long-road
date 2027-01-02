//! The road, the land and the water, built in slabs as the car comes near, all with one material.
//!
//! Along the road runs a fine strip that follows it exactly. Around it lies a square grid, coarser
//! further out, that dips under the strip. The sun never moves, so what it doesn't reach beyond
//! the shadow map (behind hills, in the woods) is worked out here once.

use super::{
    NOT_MIRRORED,
    lie::Lie,
    photo,
    sky::SkyPhoto,
    slab::{Site, Work},
    weather::{Lit, Live},
};
use crate::{
    beside::asset,
    camera::{CameraSet, MainCamera},
    drive::Drive,
    world::{TheRoad, TheTrack, on_the_long_road},
};
use bevy::platform::collections::HashMap;
use bevy::{
    asset::embedded_asset,
    camera::visibility::RenderLayers,
    light::NotShadowCaster,
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::{ShaderRef, load_shader_library},
};
use road::Road;

/// A slab is this deep, along -Z.
pub const SLAB: f32 = 96.0;
pub const TILE: f32 = 16.0;
/// The land goes this far to each side.
pub const WIDE: f32 = 1200.0;
const AHEAD: f32 = 1500.0;
const BEHIND: f32 = 300.0;
/// At the race track one goes to and fro, so there the land stays on both sides of you.
const ROUND: f32 = 1500.0;
/// There it's a lot of land, so at the start only this much is there at once, and the rest soon after.
const AT_ONCE: f32 = 700.0;

pub struct GroundPlugin;

impl Plugin for GroundPlugin {
    fn build(&self, app: &mut App) {
        load_shader_library!(app, "skins.wesl");
        load_shader_library!(app, "track.wesl");
        embedded_asset!(app, "ground.wesl");
        embedded_asset!(app, "water.wesl");
        app.add_plugins((
            MaterialPlugin::<Lit<GroundMaterial>>::default(),
            MaterialPlugin::<Lit<WaterMaterial>>::default(),
        ))
        .init_resource::<Lie>()
        .init_resource::<Slabs>()
        .add_systems(Startup, load)
        .add_systems(
            Update,
            (build.in_set(Built), hide_beyond)
                .chain()
                .after(CameraSet)
                .run_if(on_the_long_road),
        );
    }
}

/// Land on the other side of the long road than the race track.
#[derive(Component)]
pub struct Beyond;

/// From the track one would see no more of it than a hill or two over two woods, so it isn't drawn there.
/// It goes by the road one is on, and not by how far it is: so nothing comes or goes during a lap.
fn hide_beyond(drive: Res<Drive>, mut all: Query<&mut Visibility, With<Beyond>>) {
    let seen = if drive.way == road::Way::Lap {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };
    for mut one in &mut all {
        one.set_if_neq(seen);
    }
}

/// After this, `Lie` knows this frame's new slabs.
#[derive(SystemSet, Clone, PartialEq, Eq, Hash, Debug)]
pub struct Built;

/// Whether it's the race track's: `track.wesl`.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Kind {
    track: bool,
    beside: bool,
}

impl From<&GroundMaterial> for Kind {
    fn from(ground: &GroundMaterial) -> Self {
        Self {
            track: ground.track,
            beside: ground.beside,
        }
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
#[bind_group_data(Kind)]
pub struct GroundMaterial {
    #[texture(0, dimension = "2d_array")]
    #[sampler(1)]
    colours: Handle<Image>,
    #[texture(2, dimension = "2d_array")]
    #[sampler(3)]
    bumps: Handle<Image>,
    /// What the wet road mirrors, from mirror.rs.
    #[texture(4)]
    mirror: Handle<Image>,
    track: bool,
    /// Whether the track lies beside the long road, and its asphalt behind the other pictures.
    beside: bool,
}

impl Material for GroundMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://long_detour/look/ground.wesl".into()
    }

    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if key.bind_group_data.track
            && let Some(fragment) = &mut descriptor.fragment
        {
            fragment.shader_defs.push("TRACK".into());
            if key.bind_group_data.beside {
                fragment.shader_defs.push("BESIDE".into());
            }
        }
        Ok(())
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct WaterMaterial {
    #[texture(0)]
    #[sampler(1)]
    photo: Handle<Image>,
    /// What stands round it, from mirror.rs. Where there's nothing it's clear, and the sky shows.
    #[texture(2)]
    pub mirror: Handle<Image>,
}

impl Material for WaterMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://long_detour/look/water.wesl".into()
    }
    fn enable_shadows() -> bool {
        false
    }
}

#[derive(Resource)]
pub struct Skins {
    /// The road and its verge, which mirror when they're wet.
    pub ground: Handle<Lit<GroundMaterial>>,
    /// The same as your car's paint mirrors it: under the sky alone, as the mirror is made for your eyes.
    pub beside: Handle<Lit<GroundMaterial>>,
    /// Both again for the race track, which is painted by `track.wesl`.
    pub lap: Handle<Lit<GroundMaterial>>,
    pub lap_beside: Handle<Lit<GroundMaterial>>,
    /// The same for what the mirror itself shows: the land further off, and rocks.
    pub land: Handle<Lit<GroundMaterial>>,
    pub water: Handle<Lit<WaterMaterial>>,
}

/// The lake over one slab. It isn't mirrored in itself.
pub fn water(skins: &Skins, meshes: &mut Assets<Mesh>) -> impl Bundle + use<> {
    let sheet = Plane3d::default()
        .mesh()
        .size(WIDE * 2.0, SLAB)
        .build()
        .with_removed_attribute(Mesh::ATTRIBUTE_UV_0);
    (
        Mesh3d(meshes.add(sheet)),
        MeshMaterial3d(skins.water.clone()),
        RenderLayers::layer(NOT_MIRRORED),
        NotShadowCaster,
    )
}

macro_rules! ground_photos {
    ($end:literal: $($name:literal)*) => {
        [$(asset!(concat!("ground/", $name, $end))),*]
    };
}

pub fn load(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut grounds: ResMut<Assets<Lit<GroundMaterial>>>,
    mut waters: ResMut<Assets<Lit<WaterMaterial>>>,
    sky: Res<SkyPhoto>,
    live: Res<Live>,
    track: Option<Res<TheTrack>>,
) {
    let colours =
        ground_photos!(".webp": "asphalt" "asphalt_worn" "grass" "gravel" "rock" "litter");
    let bumps =
        ground_photos!("_n.webp": "asphalt" "asphalt_worn" "grass" "gravel" "rock" "litter");
    let (mut colours, mut bumps) = (colours.to_vec(), bumps.to_vec());
    // The track has its own asphalt, and all else from the same pictures. By itself it takes the long
    // road's place among them, and with it the one after the last.
    let (lap, alone) = (track.is_some(), track.is_some_and(|track| track.is_alone()));
    if lap {
        let (asphalt, rough) = (asset!("track/asphalt.webp"), asset!("track/asphalt_n.webp"));
        if alone {
            (colours[0], bumps[0]) = (asphalt, rough);
        } else {
            colours.push(asphalt);
            bumps.push(rough);
        }
    }
    let mirror = images.add(super::mirror::nothing(UVec2::ONE));
    let road = GroundMaterial {
        colours: images.add(photo::layers(&colours, true, true)),
        bumps: images.add(photo::layers(&bumps, false, false)),
        mirror: mirror.clone(),
        track: alone,
        beside: lap && !alone,
    };
    let lap = GroundMaterial {
        track: lap,
        ..road.clone()
    };
    let without_mirror = images.add(super::mirror::nothing(UVec2::ONE));
    let mut dry = |ground: &GroundMaterial, track| {
        grounds.add(live.lit(GroundMaterial {
            mirror: without_mirror.clone(),
            track,
            ..ground.clone()
        }))
    };
    commands.insert_resource(Skins {
        land: dry(&road, false),
        beside: dry(&road, road.track),
        lap_beside: dry(&lap, lap.track),
        ground: grounds.add(live.lit(road)),
        lap: grounds.add(live.lit(lap)),
        water: waters.add(live.lit(WaterMaterial {
            photo: sky.0.clone(),
            mirror,
        })),
    });
}

#[derive(Resource, Default)]
pub struct Slabs {
    pub built: HashMap<i32, Vec<Entity>>,
    work: Option<Work>,
}

/// The slabs that should be there, the nearest first.
pub fn wanted(z: f32, behind: f32) -> impl Iterator<Item = i32> {
    let here = (-z / SLAB).floor() as i32;
    let (ahead, behind) = ((AHEAD / SLAB) as i32, (behind / SLAB) as i32);
    (0..=ahead)
        .flat_map(move |d| [here + d, here - d])
        .filter(move |&i| i >= here - behind && i <= here + ahead)
}

fn build(
    mut commands: Commands,
    camera: Single<&Transform, With<MainCamera>>,
    road: Res<TheRoad>,
    skins: Res<Skins>,
    mut lie: ResMut<Lie>,
    mut slabs: ResMut<Slabs>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let z = camera.translation.z;
    let here = (-z / SLAB).floor() as i32;
    let track = road.0.off_strip(camera.translation.x, z).is_some();
    let behind = if track { ROUND } else { BEHIND };
    if !slabs.built.contains_key(&here) {
        // The start, or a jump to where the road isn't any more: all of it anew.
        let old = std::mem::take(&mut *slabs);
        let begun = old.work.into_iter().flat_map(|work| work.entities);
        for entity in old.built.into_values().flatten().chain(begun) {
            commands.entity(entity).despawn();
        }
        *lie = Lie::default();
    }
    let first = slabs.built.is_empty();
    let mut left = if track { 2 } else { 1 };
    loop {
        let mut work = match slabs.work.take() {
            Some(work) => work,
            None => match wanted(z, behind).find(|index| !slabs.built.contains_key(index)) {
                Some(index) => Work::new(index),
                None => break,
            },
        };
        work.step(&mut Site {
            commands: &mut commands,
            road: &road.0,
            skins: &skins,
            lie: &mut lie,
            meshes: &mut meshes,
        });
        if work.is_done() {
            slabs.built.insert(work.index, work.entities);
        } else {
            slabs.work = Some(work);
        }
        // All at once before the first picture; after that a piece or two a frame, so nothing stutters.
        let near = |index: i32| ((index - here).abs() as f32) * SLAB < AT_ONCE;
        let hurries = first
            && (!track || wanted(z, behind).any(|i| near(i) && !slabs.built.contains_key(&i)));
        if !hurries {
            left -= 1;
            if left == 0 {
                break;
            }
        }
    }
    let last = (-(z + behind + SLAB * 2.0) / SLAB).floor() as i32;
    if slabs.built.keys().any(|&i| i < last) {
        slabs.built.retain(|&i, entities| {
            if i < last {
                entities.iter().for_each(|&e| commands.entity(e).despawn());
            }
            i >= last
        });
        lie.forget(-(last as f32 - 10.0) * SLAB);
    }
}

/// How far along the road first gets to this `z`.
pub fn reaches(road: &Road, z: f32) -> f32 {
    let index = road.index_of(z);
    let (mut low, mut high) = (index as f32 * road::MILE, (index + 1) as f32 * road::MILE);
    for _ in 0..24 {
        let mid = (low + high) * 0.5;
        if road.at(mid).pos.z > z {
            low = mid;
        } else {
            high = mid;
        }
    }
    (low + high) * 0.5
}
