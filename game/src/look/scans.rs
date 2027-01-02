//! What lies and grows close to the road: scanned rocks, ferns, shrubs and weeds
//! from Poly Haven, packed by `tools/scan.py`. They're laid out a stretch at a time.

use super::{
    Lit, Live, NOT_MIRRORED,
    along::{Came, Eye, STRETCH, beside, holds},
    lie::Lie,
    photo,
    plants::unit,
};
use crate::{
    beside::asset, camera::MainCamera, look::ground::Built, quality::Quality, world::TheRoad,
};
use bevy::{
    asset::embedded_asset,
    camera::visibility::RenderLayers,
    light::NotShadowCaster,
    mesh::{MeshTag, MeshVertexBufferLayoutRef},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    platform::collections::HashMap,
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};
use road::{Road, Surface};
use std::f32::consts::TAU;

mod near;
mod packed;
use near::{Both, light_from};
pub(super) use packed::models;

pub struct ScansPlugin;

impl Plugin for ScansPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "scans.wesl");
        embedded_asset!(app, "scans_shadow.wesl");
        app.add_plugins(MaterialPlugin::<Lit<Scan>>::default())
            .init_resource::<Laid>()
            .add_systems(Startup, load)
            .add_systems(
                Update,
                (
                    anew.run_if(resource_changed::<Quality>),
                    lay.run_if(crate::world::on_the_long_road),
                    near::turn,
                )
                    .chain()
                    .after(Built),
            );
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub(super) struct Scan {
    #[texture(0, dimension = "2d_array")]
    #[sampler(1)]
    pub photo: Handle<Image>,
    #[texture(2, dimension = "2d_array")]
    pub bumps: Handle<Image>,
    /// How much light comes through it, 0 for a stone; how far it sways; how far off it's gone; how
    /// much brighter it is than its photograph.
    #[uniform(3)]
    pub form: Vec4,
}

impl Material for Scan {
    fn vertex_shader() -> ShaderRef {
        "embedded://long_detour/look/scans.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://long_detour/look/scans.wesl".into()
    }
    fn prepass_fragment_shader() -> ShaderRef {
        "embedded://long_detour/look/scans_shadow.wesl".into()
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
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

/// How a kind of thing is strewn.
struct Strewn {
    /// So many on each side of a stretch, in the normal setting.
    many: f32,
    /// Metres from the road's middle, and how much they crowd towards the near end: 1 evenly.
    from: f32,
    to: f32,
    crowd: f32,
    /// So many on each side under the trees further out in the high setting.
    under: f32,
    /// How many times its real size, from and to.
    size: (f32, f32),
    /// How far off it's there.
    reach: f32,
    /// Light through it, how far it sways, and how much brighter it is than its photograph.
    leaf: (f32, f32, f32),
    /// Only where there are trees.
    woods: bool,
}

impl Strewn {
    const fn in_the_woods(mut self) -> Self {
        self.woods = true;
        self
    }
}

macro_rules! scans {
    ($($name:literal $strewn:expr),* $(,)?) => {
        [$((
            asset!(concat!("scans/", $name, ".bin")),
            asset!(concat!("scans/", $name, ".webp")),
            asset!(concat!("scans/", $name, "_n.webp")),
            $strewn,
        )),*]
    };
}

const fn strewn(
    (many, under): (f32, f32),
    (from, to, crowd): (f32, f32, f32),
    size: (f32, f32),
    reach: f32,
    leaf: (f32, f32, f32),
) -> Strewn {
    Strewn {
        many,
        under,
        from,
        to,
        crowd,
        size,
        reach,
        leaf,
        woods: false,
    }
}

struct Kind {
    /// As they look nearby, then as many light ones, each with its half width in metres.
    models: Vec<(Handle<Mesh>, f32)>,
    material: Handle<Lit<Scan>>,
    strewn: Strewn,
}

impl Kind {
    /// One of its models as it looks nearby and the light one, and half its width.
    fn model(&self, dice: f32) -> (Handle<Mesh>, Handle<Mesh>, f32) {
        let models = self.models.len() / 2;
        // Turned and sized as they are, nobody misses the rest, and each is a drawing of its own.
        let stone = self.strewn.leaf.0 == 0.0;
        let different = models.min(if stone { 4 } else { 2 });
        let which = ((dice * different as f32) as usize).min(different - 1);
        let (whole, half) = self.models[which].clone();
        (whole, self.models[which + models].0.clone(), half)
    }
}

#[derive(Resource)]
struct Kinds(Vec<Kind>);

/// The furthest any of them is there.
const FURTHEST: f32 = 120.0;
/// Metres from the road's middle, where the woods have undergrowth.
const UNDER: (f32, f32) = (20.0, 62.0);

#[derive(Resource, Default)]
struct Laid(HashMap<(i32, usize), Vec<Entity>>);

fn load(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut scans: ResMut<Assets<Lit<Scan>>>,
    live: Res<Live>,
) {
    let all = scans![
        "rock_moss_set_01" strewn((2.0, 0.0), (6.0, 50.0, 1.4), (0.15, 1.3), 120.0, (0.0, 0.0, 1.0)),
        "rock_09" strewn((0.5, 0.0), (8.0, 28.0, 1.0), (2.5, 15.0), 120.0, (0.0, 0.0, 1.0)),
        "namaqualand_boulder_04" strewn((0.35, 0.0), (9.0, 62.0, 0.8), (0.3, 1.5), 120.0, (0.0, 0.0, 1.0)),
        "dead_tree_trunk_02" strewn((0.2, 0.0), (9.0, 34.0, 1.0), (0.8, 1.4), 110.0, (0.0, 0.0, 1.0)).in_the_woods(),
        "tree_stump_01" strewn((0.16, 0.0), (8.5, 28.0, 1.0), (0.8, 1.3), 90.0, (0.0, 0.0, 1.0)).in_the_woods(),
        "dry_branches_medium_01" strewn((0.5, 0.0), (5.5, 24.0, 1.2), (0.7, 1.3), 50.0, (0.0, 0.0, 1.0)),
        "fern_02" strewn((1.5, 0.0), (6.5, 24.0, 1.2), (1.3, 2.4), 80.0, (0.5, 0.25, 1.1)),
        "shrub_03" strewn((2.0, 7.0), (6.5, 22.0, 1.3), (1.6, 3.2), 80.0, (0.5, 0.3, 0.7)),
        "dead_tree_trunk" strewn((0.3, 0.0), (8.5, 32.0, 1.0), (0.9, 2.0), 100.0, (0.0, 0.0, 1.0)).in_the_woods(),
    ];
    let kinds = all.map(|(bin, webp, bumps, strewn)| {
        let (through, sway, bright) = strewn.leaf;
        Kind {
            models: models(bin)
                .into_iter()
                .map(|m| (half_width(&m), m))
                .map(|(half, m)| (meshes.add(m), half))
                .collect(),
            material: scans.add(live.lit(Scan {
                photo: images.add(photo::leafy(webp, if through > 0.0 { 0.45 } else { 0.0 })),
                bumps: images.add(photo::layers(&[bumps], false, false)),
                form: Vec4::new(through, sway, strewn.reach, bright),
            })),
            strewn,
        }
    });
    commands.insert_resource(Kinds(kinds.into()));
}

fn half_width(mesh: &Mesh) -> f32 {
    let places = mesh.attribute(Mesh::ATTRIBUTE_POSITION);
    let places = places.and_then(|places| places.as_float3()).unwrap_or(&[]);
    let far = places.iter().map(|p| p[0].abs().max(p[2].abs()));
    far.fold(0.0, f32::max)
}

/// Another setting has more of them or fewer.
fn anew(mut commands: Commands, mut laid: ResMut<Laid>) {
    for (_, things) in laid.0.drain() {
        things.iter().for_each(|&e| commands.entity(e).despawn());
    }
}

fn lay(
    mut commands: Commands,
    camera: Single<&Transform, With<MainCamera>>,
    (kinds, quality): (Res<Kinds>, Res<Quality>),
    road: Res<TheRoad>,
    mut lie: ResMut<Lie>,
    mut laid: ResMut<Laid>,
    mut came: Local<Came>,
) {
    let eye = camera.translation;
    let here = Eye::new(&road.0, eye);
    let near = |stretch: i32, kind: usize| here.off(stretch) < kinds.0[kind].strewn.reach + STRETCH;
    laid.0.retain(|&(stretch, kind), things| {
        let stays = near(stretch, kind);
        if !stays {
            things.iter().for_each(|&e| commands.entity(e).despawn());
        }
        stays
    });
    let first = came.at_once(eye, &here) && laid.0.is_empty();
    let mut left = 6;
    for stretch in here.around(&road.0, FURTHEST + STRETCH) {
        for (kind, all) in kinds.0.iter().enumerate() {
            if !near(stretch, kind) || laid.0.contains_key(&(stretch, kind)) {
                continue;
            }
            let plot = Plot {
                road: &road.0,
                stretch,
                near: eye.z,
                kind,
                more: quality.has().grass,
            };
            let things = plot.strew(all, &mut lie, &mut commands);
            laid.0.insert((stretch, kind), things);
            left -= 1;
            // All at once before the first picture, then a few a frame.
            if !first && left == 0 {
                return;
            }
        }
    }
}

struct Plot<'a> {
    road: &'a Road,
    stretch: i32,
    near: f32,
    kind: usize,
    more: f32,
}

impl Plot<'_> {
    fn strew(&self, kind: &Kind, lie: &mut Lie, commands: &mut Commands) -> Vec<Entity> {
        let strewn = &kind.strewn;
        // Most of a picture's triangles would be undergrowth: an ordinary laptop draws a third of it.
        let under = strewn.under * (self.more * 0.7 - 0.4).max(0.1);
        let many = [strewn.many * self.more.sqrt(), under].map(|many| many * 2.0);
        let mut things = vec![];
        for (under, many) in [false, true].into_iter().zip(many) {
            for i in 0..many.ceil() as u32 {
                // The others' dice again would put these beside them.
                let i = i + if under { 1000 } else { 0 };
                if (i % 1000) as f32 + self.dice(i, 9) < many {
                    things.extend(self.one((i, under), kind, lie, commands));
                }
            }
        }
        things
    }

    /// 0 to 1 for thing `i`: `k` tells its numbers apart.
    fn dice(&self, i: u32, k: u32) -> f32 {
        unit((self.stretch * 16) as u32 + self.kind as u32, i * 16 + k)
    }

    /// How much sun it gets there, and its own shade of colour.
    fn tag(&self, p: Vec3, dice: f32, lie: &mut Lie) -> u32 {
        let sun = lie.sun(self.road, p.x, p.z);
        let woods = lie.woods(p.x, p.y + 0.2, p.z, 2.0);
        let tint = 0.8 + 0.4 * dice;
        u32::from_le_bytes([sun * 255.0, tint * 100.0, woods * 255.0, 255.0].map(|n| n as u8))
    }

    /// Whether a wall, a fence or a tree stands there.
    fn taken(&self, p: Vec3) -> bool {
        let mut solids = vec![];
        self.road.solids_near(p.x, p.z, 1.0, &mut solids);
        solids.iter().any(|solid| solid.distance(p.xz()) < 0.35)
    }

    fn one(
        &self,
        (i, under): (u32, bool),
        kind: &Kind,
        lie: &mut Lie,
        commands: &mut Commands,
    ) -> Option<Entity> {
        let dice = |k| self.dice(i, k);
        let strewn = &kind.strewn;
        let side = if dice(0) < 0.5 { -1.0 } else { 1.0 };
        let out = if under {
            UNDER.0 + (UNDER.1 - UNDER.0) * dice(1).powf(1.5)
        } else {
            strewn.from + (strewn.to - strewn.from) * dice(1).powf(strewn.crowd)
        };
        let p = beside(self.road, self.stretch, dice(2), side * out, self.near);
        let ground = self.road.ground(p.x, p.z);
        // Nothing stands in a lay-by.
        let paved = ground.surface != Surface::Grass && out > 5.2;
        let bare = (under || strewn.woods) && lie.wooded(p.x, p.z) < 0.05;
        if paved || bare || !holds(self.road, p, &ground) || self.taken(p) {
            return None;
        }
        let stone = strewn.leaf.0 == 0.0;
        // Small ones are many, and the large ones lie well away from the road.
        let far_out = ((out - 7.0) / 12.0).clamp(0.12, 1.4);
        let taller = if under { 1.35 } else { 1.0 };
        let grown = if stone {
            dice(3).powi(2) * far_out
        } else {
            dice(3)
        };
        let size = strewn.size.0 + (strewn.size.1 - strewn.size.0) * grown;
        let size = size * taller;
        let height = lie
            .drawn(p.x, p.z)
            .filter(|_| out > 16.0)
            .map_or(ground.height, |(height, _)| height);
        let lean = Quat::from_rotation_arc(Vec3::Y, Vec3::Y.lerp(ground.normal, 0.7).normalize());
        let at = Transform::from_translation(p.with_y(height - 0.02))
            .with_rotation(lean * Quat::from_rotation_y(dice(4) * TAU))
            .with_scale(Vec3::splat(size));
        let (whole, light, half) = kind.model(dice(5));
        // Under the trees it's shady as it is.
        let shadowless = strewn.reach < 50.0 || under;
        let small = !shadowless && half * size < if stone { 0.5 } else { 1.3 };
        let tag = self.tag(p.with_y(height), dice(6), lie);
        let mut thing = commands.spawn((
            Mesh3d(light.clone()),
            Both {
                whole,
                light,
                from: light_from(half * size),
                is_light: true,
                small,
            },
            MeshMaterial3d(kind.material.clone()),
            MeshTag::new(tag),
            at,
        ));
        // Too small for anyone to miss in a puddle, and most of them for their shadows to be missed.
        if !stone || size < 0.5 {
            thing.insert(RenderLayers::layer(NOT_MIRRORED));
        }
        if shadowless || small {
            thing.insert(NotShadowCaster);
        }
        Some(thing.id())
    }
}
