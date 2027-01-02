//! What stands round your car, for its paint, chrome and glass to mirror: a cube of small pictures
//! with the car in the middle. One camera draws one side of it in every second frame (in every one in the
//! ultra setting), which costs a fraction of a picture. By then the car is metres further on, and
//! `sides.rs` sees to it that nobody notices. The cube doesn't turn with the car, or its older sides would be
//! turned wrong. There's no sixth, below: what the sills mirror is the road beside the car. Only what stands there is in it. Where a side is empty,
//! the paint mirrors the sky's photograph, which is sharper: see `surroundings.wesl`.
//!
//! Racing games have done it like this for long, one side after the other.

mod sides;

pub use self::sides::LAYERS;

use self::sides::Sides;
use super::bend::Bends;
use crate::{camera::MainCamera, car_body::Body, drive::Drive, quality::Quality};
use bevy::{
    camera::{
        CameraUpdateSystems, Exposure, Hdr, ManualTextureViewHandle, RenderTarget,
        primitives::{CUBE_MAP_FACES, Frustum},
        visibility::{RenderLayers, VisibilitySystems},
    },
    core_pipeline::tonemapping::{DebandDither, Tonemapping},
    light::{Cascades, ShadowFilteringMethod, SimulationLightSystems},
    prelude::*,
    render::{
        Render, RenderApp, RenderSystems,
        camera::SortedCameras,
        extract_resource::{ExtractResource, ExtractResourcePlugin},
        render_resource::{
            Extent3d, Texture, TextureDescriptor, TextureDimension, TextureFormat, TextureUsages,
            TextureViewDescriptor, TextureViewDimension,
        },
        renderer::{RenderDevice, RenderQueue},
        texture::{ManualTextureView, ManualTextureViews},
    },
    shape::ViewFrustum,
};

/// Pixels along a side.
const SIDE: u32 = 128;
const FORMAT: TextureFormat = TextureFormat::Rgba16Float;
/// The sky's dome is on this layer, and this camera doesn't look at it.
pub const SKY: usize = 2;
/// Nor at trees with all their branches, on this one: it sees the far picture of every tree.
pub const WITH_BRANCHES: usize = 3;
/// Nor at your own car, which would stand all round it.
pub const YOURS: usize = 4;
/// Only this camera sees what's on this layer: the road, which mirrors and so can't be in a mirror itself.
pub const FOR_PAINT: usize = 6;
/// What every other camera looks at: whoever adds a layer to leave out here, adds it to these.
pub const EVERYTHING: [usize; 4] = [0, SKY, WITH_BRANCHES, YOURS];
/// Metres. What stands further off is a hair on the paint.
const FAR: f32 = 300.0;
/// Which sides it draws, as in `CUBE_MAP_FACES`.
const SIDES: [usize; 5] = [0, 4, 1, 2, 5];
/// What's nearer isn't in it: whoever drives. Metres.
const NEAR: f32 = 0.9;
/// The middle of the cube, over the road.
const HIGH: f32 = 0.9;
/// The first of the numbers under which Bevy knows the sides.
const VIEWS: u32 = 7100;
/// Before the lake's mirror. No other camera has this number.
const ORDER: isize = -2;

pub struct SurroundingsPlugin;

impl Plugin for SurroundingsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Rests>()
            .add_plugins(ExtractResourcePlugin::<Rests>::default())
            .add_systems(First, mark_yours)
            .add_systems(PostStartup, spawn)
            .add_systems(
                PostUpdate,
                (
                    look_round
                        .after(TransformSystems::Propagate)
                        .before(CameraUpdateSystems),
                    end_far_off
                        .after(VisibilitySystems::UpdateFrusta)
                        .before(VisibilitySystems::CheckVisibility),
                    without_shadow_map
                        .after(SimulationLightSystems::UpdateDirectionalLightCascades)
                        .before(SimulationLightSystems::UpdateLightFrusta),
                ),
            );
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            render.add_systems(Render, rest.in_set(RenderSystems::PrepareBindGroups));
        }
    }
}

#[derive(Component)]
struct Round;

/// Whether no side is drawn in this frame.
#[derive(Resource, Clone, Copy, Default, PartialEq, ExtractResource)]
#[extract_app(RenderApp)]
struct Rests(bool);

/// Leaves the camera out of what's about to be drawn. If it were switched off instead, the engine
/// would forget what it had sorted for it, and sort it all again two frames later.
fn rest(rests: Res<Rests>, mut cameras: ResMut<SortedCameras>) {
    if rests.0 {
        cameras.0.retain(|camera| camera.order != ORDER);
    }
}

/// The cube, empty.
pub fn cube(device: &RenderDevice) -> Texture {
    device.create_texture(&TextureDescriptor {
        label: Some("round the car"),
        size: Extent3d {
            width: SIDE,
            height: SIDE,
            depth_or_array_layers: LAYERS as u32,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: FORMAT,
        usage: TextureUsages::TEXTURE_BINDING | TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    })
}

fn spawn(mut commands: Commands, bends: Res<Bends>, mut views: ResMut<ManualTextureViews>) {
    for side in 0..LAYERS as u32 {
        let view = bends.cube().create_view(&TextureViewDescriptor {
            dimension: Some(TextureViewDimension::D2),
            base_array_layer: side,
            array_layer_count: Some(1),
            ..default()
        });
        views.insert(
            ManualTextureViewHandle(VIEWS + side),
            ManualTextureView {
                texture_view: view,
                size: UVec2::splat(SIDE),
                view_format: FORMAT,
            },
        );
    }
    commands.spawn((
        Round,
        Camera3d::default(),
        crate::night::small_grid(),
        Camera {
            order: ORDER,
            is_active: false,
            clear_color: ClearColorConfig::Custom(Color::NONE),
            ..default()
        },
        RenderTarget::TextureView(ManualTextureViewHandle(VIEWS)),
        RenderLayers::from_layers(&[0, FOR_PAINT]),
        Hdr,
        Tonemapping::None,
        DebandDither::Disabled,
        ShadowFilteringMethod::Hardware2x2,
        DistanceFog::default(),
        EnvironmentMapLight::default(),
        Exposure::default(),
    ));
}

type Main = (
    &'static Camera,
    &'static Msaa,
    &'static DistanceFog,
    &'static EnvironmentMapLight,
);
type Ours = (
    &'static mut Camera,
    &'static mut RenderTarget,
    &'static mut Transform,
    &'static mut GlobalTransform,
    &'static mut Projection,
    &'static mut Msaa,
    &'static mut DistanceFog,
    &'static mut EnvironmentMapLight,
);

fn look_round(
    (quality, drive): (Res<Quality>, Res<Drive>),
    (bends, queue): (Res<Bends>, Res<RenderQueue>),
    main: Single<Main, (With<MainCamera>, Without<Round>)>,
    round: Single<Ours, With<Round>>,
    (mut sides, mut told, mut rest): (Local<Sides>, Local<bool>, Local<u32>),
    mut rests: ResMut<Rests>,
) {
    let (seen, msaa, fog, sky) = main.into_inner();
    let (mut camera, mut target, mut place, mut place_now, mut lens, mut smooth, mut haze, mut lit) =
        round.into_inner();
    let every = quality.has().round;
    let on = every > 0 && seen.is_active && !super::leaves_out("noround");
    // Where it's drawn, which goes on evenly from frame to frame.
    let pose = drive.pose();
    let (at, ahead) = (pose.translation + Vec3::Y * HIGH, pose.forward());
    let ahead = Vec2::new(ahead.x, ahead.z).normalize_or(Vec2::NEG_Y);
    sides.go_on(at);
    // The first five at once, and then one every so many frames.
    let draws = on && (!sides.are_there() || *rest + 1 >= every);
    // Every side has to have been drawn once.
    let ready = on && sides.are_there();
    let drawn = draws.then(|| sides.next(at));
    if !on {
        sides.forget();
    }
    if ready {
        bends.round(&queue, ahead, &sides.told(at, every));
    } else if *told {
        bends.round(&queue, Vec2::ZERO, &[Vec4::ZERO; LAYERS]);
    }
    *told = ready;
    camera.set_if_neq_active(on);
    rests.set_if_neq(Rests(on && !draws));
    let Some((side, layer)) = drawn else {
        *rest += 1;
        return;
    };
    *rest = 0;
    *target = RenderTarget::TextureView(ManualTextureViewHandle(VIEWS + layer as u32));
    *place = towards(side, at);
    *place_now = GlobalTransform::from(*place);
    *lens = Projection::Perspective(PerspectiveProjection {
        fov: std::f32::consts::FRAC_PI_2,
        aspect_ratio: 1.0,
        near: NEAR,
        near_clip_plane: Vec4::new(0.0, 0.0, -1.0, -NEAR),
        far: FAR,
    });
    // The same as yours, so that not one shader has to be made for it.
    smooth.set_if_neq(*msaa);
    haze.clone_from(fog);
    lit.clone_from(sky);
}

/// How the camera stands that draws this side. The cube's own axes are the world's, but for z: that's
/// turned round, as a cube is looked at from outside.
fn towards(side: usize, at: Vec3) -> Transform {
    let face = &CUBE_MAP_FACES[side];
    let turned = Transform::IDENTITY.looking_to(face.target, face.up);
    Transform::from_translation(at).with_rotation(turned.rotation)
}

trait Switch {
    fn set_if_neq_active(&mut self, on: bool);
}

impl Switch for Mut<'_, Camera> {
    fn set_if_neq_active(&mut self, on: bool) {
        if self.is_active != on {
            self.is_active = on;
        }
    }
}

/// Your car's own parts, and what is hung on them later.
fn mark_yours(
    mut commands: Commands,
    new: Query<Entity, (Added<Mesh3d>, Without<RenderLayers>)>,
    above: Query<&ChildOf>,
    bodies: Query<(), With<Body>>,
) {
    for part in &new {
        if above.iter_ancestors(part).any(|one| bodies.contains(one)) {
            commands.entity(part).insert(RenderLayers::layer(YOURS));
        }
    }
}

/// The engine leaves out what's beside a picture, not what's too far off. This camera needs no near
/// end, so the far one is looked at in its place.
fn end_far_off(round: Single<&mut Frustum, With<Round>>) {
    let mut ends = round.into_inner();
    ends.half_spaces[ViewFrustum::NEAR_PLANE_IDX] = ends.half_spaces[ViewFrustum::FAR_PLANE_IDX];
}

/// As for the lake's mirror: the shade that was worked out beforehand will do.
fn without_shadow_map(round: Single<Entity, With<Round>>, mut suns: Query<&mut Cascades>) {
    for mut sun in &mut suns {
        if let Some(cascades) = sun.cascades.get_mut(&*round) {
            cascades.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where on which side WebGPU looks for direction `r`, -1 to 1 to the right and down.
    fn looked_up(r: Vec3) -> (usize, Vec2) {
        let a = r.abs();
        let (side, s, t, m) = if a.x >= a.y && a.x >= a.z {
            if r.x > 0.0 {
                (0, -r.z, -r.y, a.x)
            } else {
                (1, r.z, -r.y, a.x)
            }
        } else if a.y >= a.z {
            if r.y > 0.0 {
                (2, r.x, r.z, a.y)
            } else {
                (3, r.x, -r.z, a.y)
            }
        } else if r.z > 0.0 {
            (4, r.x, -r.y, a.z)
        } else {
            (5, -r.x, -r.y, a.z)
        };
        (side, Vec2::new(s, t) / m)
    }

    #[test]
    fn paint_finds_a_thing_on_the_side_it_was_drawn_on() {
        for way in [
            Vec3::new(0.9, 0.2, -0.3),
            Vec3::new(-0.9, 0.3, 0.4),
            Vec3::new(0.2, 0.9, 0.3),
            Vec3::new(0.1, -0.2, -0.9),
            Vec3::new(0.3, 0.2, 0.9),
        ] {
            // As `in_cube` in surroundings.wesl does it.
            let (side, at) = looked_up(Vec3::new(way.x, way.y, -way.z));
            assert!(SIDES.contains(&side), "{side}");
            let seen = towards(side, Vec3::ZERO)
                .to_matrix()
                .inverse()
                .transform_vector3(way);
            assert!(seen.z < 0.0);
            let drawn = Vec2::new(seen.x, -seen.y) / -seen.z;
            assert!(
                (drawn - at).length() < 1e-3,
                "{way} on {side}: {drawn}, {at}"
            );
        }
    }
}
