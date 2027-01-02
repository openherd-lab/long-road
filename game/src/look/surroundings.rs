//! What stands round your car, for its paint, chrome and glass to mirror: a cube of small pictures
//! with the car in the middle. One camera draws one side of it in every second frame (in every one in the
//! ultra setting), so none is older than a sixth of a second, and it costs a fraction of a picture. There's no sixth, below: what the
//! sills mirror is the road beside the car. Only what stands there is in it. Where a side is empty,
//! the paint mirrors the sky's photograph, which is sharper: see `surroundings.wesl`.
//!
//! Racing games have done it like this for long, one side after the other.
//!
//! At 100 km/h the car is five metres further on before a side is drawn again. So each side keeps from
//! where it was drawn, and the paint looks up what it would see from there: `found` in `surroundings.wesl`.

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
/// How far each picture reaches past its side, to all sides: 1 would be not at all. Where the car has
/// moved since, the paint needs what's just beyond. The same as in `surroundings.wesl`.
const REACH: f32 = 1.25;
/// The most a side is drawn from ahead of the car, in metres.
const MOST_LEAD: f32 = 5.0;
/// Metres in one frame that nobody drives.
const JUMP: f32 = 20.0;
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
            depth_or_array_layers: 6,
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
    for side in 0..6 {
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

/// From where each side was drawn, and where your car was in the last frame.
#[derive(Default)]
struct Drawn {
    from: [(Vec3, Vec3); 6],
    last: Option<Vec3>,
}

impl Drawn {
    /// How far the car went in this frame, if it wasn't put somewhere else.
    fn step(&mut self, at: Vec3) -> Option<Vec3> {
        let step = at - self.last.replace(at).unwrap_or(at);
        (step.length() < JUMP).then_some(step)
    }

    /// For each side, seen from the car as it is now: how far to the right and ahead it was drawn from, and
    /// the cosine and sine of how far the car has turned to the right since.
    fn seen_from(&self, at: Vec3, ahead: Vec3) -> [Vec4; 6] {
        let right = Vec3::new(-ahead.z, 0.0, ahead.x);
        self.from.map(|(from, was)| {
            let off = from - at;
            Vec4::new(
                off.dot(right),
                off.dot(ahead),
                was.dot(ahead),
                -was.dot(right),
            )
        })
    }
}

/// How far from the car to draw this side, if it goes `step` a frame and each is drawn every `every`
/// frames: in the middle of where it will be until the next time. Not ahead and behind: there are
/// others there, who go along.
fn lead(side: usize, step: Vec3, every: u32) -> Vec3 {
    if side > 2 {
        return Vec3::ZERO;
    }
    (step * (SIDES.len() as f32 * every as f32 * 0.5)).clamp_length_max(MOST_LEAD)
}

fn look_round(
    (quality, drive): (Res<Quality>, Res<Drive>),
    (bends, queue): (Res<Bends>, Res<RenderQueue>),
    main: Single<Main, (With<MainCamera>, Without<Round>)>,
    round: Single<Ours, With<Round>>,
    (mut turn, mut drawn, mut rest): (Local<usize>, Local<Drawn>, Local<u32>),
    mut rests: ResMut<Rests>,
) {
    let (seen, msaa, fog, sky) = main.into_inner();
    let (mut camera, mut target, mut place, mut place_now, mut lens, mut smooth, mut haze, mut lit) =
        round.into_inner();
    let every = quality.has().round;
    let on = every > 0 && seen.is_active && !super::leaves_out("noround");
    // Where it's shown, between two steps of the physics: what it mirrors would tremble otherwise.
    let pose = drive.pose();
    let at = pose.translation;
    let ahead = pose.forward().with_y(0.0).normalize_or(Vec3::NEG_Z);
    let step = drawn.step(at).unwrap_or_else(|| {
        // Put somewhere else: nothing it has drawn is any use there.
        *turn = 0;
        Vec3::ZERO
    });
    // Every side has to have been drawn once.
    let ready = on && *turn >= SIDES.len();
    // The first five at once, and then one every so many frames.
    let draws = on && (!ready || *rest + 1 >= every);
    camera.set_if_neq_active(on);
    rests.set_if_neq(Rests(on && !draws));
    if !draws {
        *rest += 1;
        *turn = if on { *turn } else { 0 };
        tell(&bends, &queue, ready, drawn.seen_from(at, ahead), ahead);
        return;
    }
    *rest = 0;
    let side = SIDES[*turn % SIDES.len()];
    *turn += 1;
    *target = RenderTarget::TextureView(ManualTextureViewHandle(VIEWS + side as u32));
    let from = at + lead(side, step, every);
    drawn.from[side] = (from, ahead);
    tell(&bends, &queue, ready, drawn.seen_from(at, ahead), ahead);
    *place = towards(side, from + Vec3::Y * HIGH, ahead);
    *place_now = GlobalTransform::from(*place);
    *lens = Projection::Perspective(PerspectiveProjection {
        fov: 2.0 * REACH.atan(),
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

/// Nothing is mirrored until every side is there, and that's how the paint knows.
fn tell(bends: &Bends, queue: &RenderQueue, ready: bool, drawn: [Vec4; 6], ahead: Vec3) {
    let heading = if ready { ahead.xz() } else { Vec2::ZERO };
    bends.head(queue, heading, &drawn);
}

/// How the camera stands that draws this side, when the car looks `ahead`.
fn towards(side: usize, at: Vec3, ahead: Vec3) -> Transform {
    let face = &CUBE_MAP_FACES[side];
    let turn = Quat::from_mat3(&Mat3::from_cols(-ahead.cross(Vec3::NEG_Y), Vec3::Y, -ahead));
    let turned = Transform::IDENTITY.looking_to(face.target, face.up);
    Transform::from_translation(at).with_rotation(turn * turned.rotation)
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
mod tests;
