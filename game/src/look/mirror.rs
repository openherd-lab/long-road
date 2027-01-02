//! What the lake and the wet road mirror on `high` and `ultra`: a second camera, as far below them as
//! yours is above, draws what stands there into an image, and `water.wesl` and `ground.wesl` look it
//! up. After Bevy's example `mirror`. Only while there's water in view or the road is wet.

mod near;

use self::near::only_what_is_near;
use super::{
    Lit, Weather,
    ground::{GroundMaterial, Skins, WaterMaterial},
    surroundings::EVERYTHING,
};
use crate::{
    camera::MainCamera,
    drive::Drive,
    early::{Early, Turn},
    quality::Quality,
    shot::Shot,
    world::TheRoad,
};
use bevy::{
    camera::{
        CameraUpdateSystems, Exposure, Hdr, RenderTarget,
        visibility::{RenderLayers, VisibilitySystems},
    },
    core_pipeline::{
        core_3d::OnePass,
        tonemapping::{DebandDither, Tonemapping},
    },
    light::{Cascades, ShadowFilteringMethod, SimulationLightSystems},
    prelude::*,
    render::render_resource::TextureFormat,
};

/// For what only your own eyes see, and the lake doesn't mirror: the water itself, rain,
/// and what brings its own mirror image.
pub const NOT_MIRRORED: usize = 1;

/// What stands further off than so many metres is a line in the wet road, and the haze has it.
const ROAD_SEES: f32 = 260.0;

/// How wet the road is when it begins to mirror, and when it does so fully. Drier, one hardly sees it.
const MIRRORS: (f32, f32) = (0.25, 0.35);

/// So many seconds until the wet road mirrors all it can.
const COMES_UP: f32 = 1.5;

pub struct MirrorPlugin;

impl Plugin for MirrorPlugin {
    fn build(&self, app: &mut App) {
        // To compare with a mirror that has everything.
        let all = super::leaves_out("farmirror");
        app.init_resource::<Mirror>()
            .add_systems(PostStartup, spawn)
            // Here, as Bevy forgets what was in view early in `PostUpdate`.
            .add_systems(PreUpdate, (look_for_water, look_at_the_road).chain())
            .add_systems(
                PostUpdate,
                (
                    (fit, follow)
                        .chain()
                        .after(TransformSystems::Propagate)
                        .before(CameraUpdateSystems),
                    only_what_is_near
                        .after(VisibilitySystems::CheckVisibility)
                        .run_if(move || !all),
                    without_shadow_map
                        .after(SimulationLightSystems::UpdateDirectionalLightCascades)
                        .before(SimulationLightSystems::UpdateLightFrusta),
                ),
            );
    }
}

/// A flat mirror: all points `p` with `p.dot(up) == height`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Plane {
    up: Vec3,
    height: f32,
    road: bool,
    /// 1 when it has only just come, 0 from a second later on.
    faint: f32,
}

impl Plane {
    fn water(level: f32) -> Self {
        Self {
            up: Vec3::Y,
            height: level,
            road: false,
            faint: 0.0,
        }
    }

    /// For `mirror` in light.wesl. How faint it is on the road goes behind the point.
    pub fn numbers(&self) -> [f32; 4] {
        let kind = if self.road {
            2.0 + 0.99 * self.faint
        } else {
            1.0
        };
        [self.height, kind, self.up.x, self.up.z]
    }
}

#[derive(Resource)]
pub struct Mirror {
    /// What mirrors right now, if anything does.
    pub plane: Option<Plane>,
    /// So many frames it still has to look at what you see, before it's used for the first time.
    /// Nothing shows that, but then its shaders are ready before the first lake, those for your car,
    /// too.
    rehearses: u8,
    /// How far it has come up on the wet road, which at the start shows before this is ready.
    up: f32,
    /// To measure what it costs.
    off: bool,
}

impl Mirror {
    /// After a jump to another place nobody has seen the road dry, so it's wet from the first picture on.
    pub fn comes_at_once(&mut self) {
        self.up = 1.0;
    }
}

impl FromWorld for Mirror {
    fn from_world(world: &mut World) -> Self {
        // A picture doesn't wait for that.
        let shot = world.contains_resource::<Shot>();
        Self {
            plane: None,
            rehearses: if shot { 0 } else { 6 },
            up: if shot { 1.0 } else { 0.0 },
            off: super::leaves_out("nomirror"),
        }
    }
}

#[derive(Component)]
struct MirrorCamera;

/// Before there's anything to mirror, and on `low` and `normal`: one pixel with nothing in it.
pub fn nothing(size: UVec2) -> Image {
    Image::new_target_texture(size.x, size.y, TextureFormat::Rgba16Float, None)
}

fn spawn(
    mut commands: Commands,
    main: Single<Entity, With<MainCamera>>,
    skins: Res<Skins>,
    waters: Res<Assets<Lit<WaterMaterial>>>,
) {
    commands
        .entity(*main)
        .insert(RenderLayers::from_layers(&EVERYTHING).with(NOT_MIRRORED));
    let Some(water) = waters.get(&skins.water) else {
        return;
    };
    commands.spawn((
        MirrorCamera,
        RenderLayers::from_layers(&EVERYTHING),
        Camera3d::default(),
        crate::night::small_grid(),
        Camera {
            order: -1,
            is_active: false,
            // A mirror image has its triangles the wrong way round.
            invert_culling: true,
            clear_color: ClearColorConfig::Custom(Color::NONE),
            ..default()
        },
        RenderTarget::Image(water.base.mirror.clone().into()),
        Hdr,
        OnePass,
        Msaa::Off,
        Tonemapping::None,
        DebandDither::Disabled,
        ShadowFilteringMethod::Hardware2x2,
        DistanceFog::default(),
        EnvironmentMapLight::default(),
        Exposure::default(),
    ));
}

/// The image is as large as the setting says, a part of the window.
fn fit(
    (quality, drive): (Res<Quality>, Res<Drive>),
    main: Single<&Camera, With<MainCamera>>,
    skins: Res<Skins>,
    mut waters: ResMut<Assets<Lit<WaterMaterial>>>,
    mut grounds: ResMut<Assets<Lit<GroundMaterial>>>,
    mut images: ResMut<Assets<Image>>,
    mut last: Local<UVec2>,
) {
    let part = quality.at(drive.grey()).mirror;
    let window = main.physical_target_size().unwrap_or(UVec2::ONE);
    let size = (window.as_vec2() * part).as_uvec2().max(UVec2::ONE);
    if *last == size {
        return;
    }
    *last = size;
    if let Some(water) = waters.get_mut(&skins.water) {
        // `into_inner` marks it as changed, or it would go on looking at the old image.
        let _ = images.insert(&water.into_inner().base.mirror, nothing(size));
    }
    for skin in [&skins.ground, &skins.lap] {
        if let Some(ground) = grounds.get_mut(skin) {
            ground.into_inner();
        }
    }
}

type Copied = (
    &'static GlobalTransform,
    &'static Projection,
    &'static DistanceFog,
    &'static EnvironmentMapLight,
);
type Below = (
    &'static mut Camera,
    &'static mut Transform,
    &'static mut GlobalTransform,
    &'static mut Projection,
    &'static mut DistanceFog,
    &'static mut EnvironmentMapLight,
);

/// The nearest water that was in view in the last frame, unless one is under it.
fn look_for_water(
    (quality, drive, early): (Res<Quality>, Res<Drive>, Early),
    main: Single<&GlobalTransform, With<MainCamera>>,
    waters: Query<
        (&GlobalTransform, &ViewVisibility),
        (
            With<MeshMaterial3d<Lit<WaterMaterial>>>,
            Without<MainCamera>,
        ),
    >,
    mut mirror: ResMut<Mirror>,
) {
    mirror.plane = None;
    if quality.at(drive.grey()).mirror == 0.0 || mirror.off {
        return;
    }
    if mirror.rehearses > 0 {
        if !early.waits(Turn::Mirror) {
            mirror.rehearses -= 1;
        }
        return;
    }
    let eye = main.translation();
    let nearest = waters
        .iter()
        .filter(|(_, seen)| seen.get())
        .map(|(at, _)| at.translation())
        .min_by(|a, b| (a.z - eye.z).abs().total_cmp(&(b.z - eye.z).abs()));
    let level = nearest.map(|at| at.y).filter(|level| eye.y > level + 0.05);
    mirror.plane = level.map(Plane::water);
}

/// On a wet road it's the road instead: as flat as it lies for the next metres ahead of the car.
fn look_at_the_road(
    (quality, weather): (Res<Quality>, Res<Weather>),
    (drive, road, time): (Res<Drive>, Res<TheRoad>, Res<Time>),
    main: Single<&GlobalTransform, With<MainCamera>>,
    mut mirror: ResMut<Mirror>,
) {
    if weather.wet < MIRRORS.0
        || quality.at(drive.grey()).mirror == 0.0
        || mirror.off
        || mirror.rehearses > 0
    {
        return;
    }
    let (from, to) = (drive.ahead(&road, -4.0), drive.ahead(&road, 18.0));
    let up = from.right.cross(to.pos - from.pos).normalize();
    let plane = Plane {
        up,
        height: up.dot(from.pos),
        road: true,
        faint: 1.0
            - mirror
                .up
                .min(f32::inverse_lerp(MIRRORS.0, MIRRORS.1, weather.wet)),
    };
    if main.translation().dot(up) > plane.height + 0.05 {
        mirror.plane = Some(plane);
        mirror.up = (mirror.up + time.delta_secs() / COMES_UP).min(1.0);
    }
}

fn follow(
    (mirror, quality, drive, early): (Res<Mirror>, Res<Quality>, Res<Drive>, Early),
    main: Single<Copied, (With<MainCamera>, Without<MirrorCamera>)>,
    below: Single<Below, With<MirrorCamera>>,
) {
    let (eye, projection, fog, sky) = main.into_inner();
    let (mut camera, mut place, mut place_now, mut projection_below, mut fog_below, mut sky_below) =
        below.into_inner();
    let rehearses = mirror.rehearses > 0
        && !mirror.off
        && quality.at(drive.grey()).mirror > 0.0
        && !early.waits(Turn::Mirror);
    camera.is_active = rehearses || mirror.plane.is_some();
    let (true, Projection::Perspective(lens)) = (camera.is_active, projection) else {
        return;
    };
    let (mut world, mut lens) = (eye.to_matrix(), lens.clone());
    if let Some(plane) = &mirror.plane {
        world = mirrored(&world, plane);
        lens.near_clip_plane = above(world, plane);
        if plane.road {
            lens.far = ROAD_SEES;
        }
    }
    *place = Transform::from_matrix(world);
    *place_now = GlobalTransform::from(world);
    *projection_below = Projection::Perspective(lens);
    fog_below.clone_from(fog);
    sky_below.clone_from(sky);
}

/// Where the camera stands and looks in the mirror.
fn mirrored(eye: &Mat4, Plane { up, height, .. }: &Plane) -> Mat4 {
    let turned = |v: Vec3| (v - 2.0 * v.dot(*up) * *up).extend(0.0);
    let over = Mat4::from_cols(
        turned(Vec3::X),
        turned(Vec3::Y),
        turned(Vec3::Z),
        (2.0 * height * *up).extend(1.0),
    );
    over * *eye
}

/// The plane it sees nothing below, as the camera has it: just over the mirror.
fn above(world: Mat4, Plane { up, height, .. }: &Plane) -> Vec4 {
    world.transpose() * up.extend(-(height + 0.01))
}

/// A second shadow map would draw everything near twice. Without it, `sunshine` in light.wesl takes
/// the shade that was worked out beforehand.
fn without_shadow_map(below: Single<Entity, With<MirrorCamera>>, mut suns: Query<&mut Cascades>) {
    for mut sun in &mut suns {
        if let Some(cascades) = sun.cascades.get_mut(&*below) {
            cascades.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mirror_shows_a_thing_where_the_eye_sees_its_place_in_the_water() {
        let eye =
            Transform::from_xyz(3.0, 7.0, -20.0).looking_at(Vec3::new(40.0, 1.0, -60.0), Vec3::Y);
        let level = 2.0;
        let world = mirrored(&eye.to_matrix(), &Plane::water(level));
        // A lantern, and the spot below the water where its image seems to be.
        let lantern = Vec3::new(90.0, 22.0, -110.0);
        let image = lantern.with_y(2.0 * level - lantern.y);
        let real = world.inverse().transform_point3(lantern);
        let seen = eye.to_matrix().inverse().transform_point3(image);
        assert!((real - seen).length() < 1e-3);
        let plane = above(world, &Plane::water(level));
        assert!(plane.dot(real.extend(1.0)) > 0.0);
        let sunk = world
            .inverse()
            .transform_point3(lantern.with_y(level - 1.0));
        assert!(plane.dot(sunk.extend(1.0)) < 0.0);
    }
}
