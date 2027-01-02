//! What makes a photograph of it, worked out from the finished picture and its depth: shade where
//! things meet, blur at speed, contrast, a flare. Nothing is drawn twice for it. `picture.wesl` has
//! the looks, `picture/passes.rs` the passes.

mod passes;

use super::{Weather, sun_direction};
use crate::{
    camera::{CameraSet, MainCamera},
    car_body::WheelOf,
    drive::Drive,
    quality::Quality,
    storm::Storm,
};
use bevy::{
    asset::embedded_asset,
    camera::CameraUpdateSystems,
    math::{DMat4, Vec4},
    prelude::*,
    render::{
        RenderApp,
        extract_component::ExtractComponent,
        render_resource::{ShaderType, TextureUsages},
    },
    shader::load_shader_library,
};
use std::sync::OnceLock;

pub struct PicturePlugin;

impl Plugin for PicturePlugin {
    fn build(&self, app: &mut App) {
        load_shader_library!(app, "lens.wesl");
        load_shader_library!(app, "enlarge.wesl");
        load_shader_library!(app, "film.wesl");
        embedded_asset!(app, "picture.wesl");
        app.add_plugins(passes::PassesPlugin)
            .add_systems(
                Update,
                develop
                    .run_if(resource_changed::<Quality>)
                    .before(CameraSet),
            )
            .add_systems(
                PostUpdate,
                follow
                    .after(CameraUpdateSystems)
                    .after(TransformSystems::Propagate),
            );
    }
}

/// For the camera whose picture it is; what the shader gets to know.
#[derive(Component, ExtractComponent, ShaderType, Clone, Copy, Default)]
#[extract_app(RenderApp)]
struct Picture {
    /// From a place in this picture to where it was in the last one.
    before: Mat4,
    /// From a place in the picture to metres on your car, which stays sharp.
    car: Mat4,
    /// Half the picture's width and height, one metre away; how near it begins; width / height.
    lens: Vec4,
    /// Where the sun is, 0 to 1 from the top left; how bright; how dark the night is.
    sun: Vec4,
    /// Where the camera is going, 0 to 1 from the top left; how much it looks that way, 0 to 1;
    /// how many drops are on the glass, 0 to 1.
    goal: Vec4,
    /// How long the shutter is open, in frames; how grey the day is; how far the eye is open; the seconds.
    look: Vec4,
    /// From metres on your car to a place in the picture: the other way round than `car`.
    from_car: Mat4,
    /// Where each of your wheels is on the car, and how far it turns while the shutter is open, radians.
    hubs: [Vec4; 4],
    /// Which way each one's axle points; beside them what flies by: metres driven, how long its lines
    /// are in metres, how bright they are.
    axles: [Vec4; 4],
    /// Which way is up, seen from the camera; how high it is above the ground the mist lies on.
    up: Vec4,
    /// Which way the sun is, seen from the camera; how thick the mist is on the ground, per metre.
    sunward: Vec4,
    /// The mist's own light; how much of the sun is in it.
    mist: Vec4,
    /// What part of the picture's width and height the scene is drawn at, and that in pixels.
    scene: Vec4,
    /// How the picture is developed: how much the shade is lifted, contrast, how bright its middle
    /// grey becomes, how much it's sharpened.
    film: Vec4,
}

/// The evening's: what lies in the shade can just be read, and trees and grass have body. By night the
/// shade is lifted more, see `film.wesl`.
const FAIR: Vec4 = Vec4::new(0.55, 1.32, 1.20, 0.13);
/// A storm's: it's dark enough as it is.
const STORM: Vec4 = Vec4::new(0.85, 1.28, 1.34, 0.13);
/// An even grey day's: under a roof it's black, and a bright cloud is white. Worked out from how bright
/// the same things are in another game's rain, through the film curve that comes after (Tony McMapface).
const GREY: Vec4 = Vec4::new(0.0, 1.40, 0.95, 0.18);

/// The shutter stays open so long, whatever the frame rate, for what goes by and for your wheels: these
/// turn so fast that they'd be a disc. Seconds.
const BLUR: f32 = 1.0 / 28.0;
const SHUTTER: f32 = 1.0 / 100.0;
/// Once a wheel has turned this far, every spoke has been everywhere. Radians.
const MOST_TURNED: f32 = 1.6;

/// The scene is drawn at 85 % of the width and height, or as much as `?scene=1` says, and `finish` makes
/// all of the picture from it. What's written and what glows is as fine as the picture.
fn scene(all: UVec2) -> Vec4 {
    let share = page::scene();
    let share = if (0.3..1.0).contains(&share) {
        share
    } else {
        1.0
    };
    let size = (all.as_vec2() * share).round().max(Vec2::ONE);
    let share = size / all.as_vec2().max(Vec2::ONE);
    share.extend(size.x).extend(size.y)
}

/// `?film=0,1.4,0.95,0.18` tries out other numbers, without building anything.
fn film(weather: &Weather) -> Vec4 {
    static ASKED: OnceLock<Option<Vec4>> = OnceLock::new();
    let asked = ASKED.get_or_init(|| <[f32; 4]>::try_from(page::film()).ok().map(Vec4::from));
    asked.unwrap_or(FAIR.lerp(STORM, weather.cloud).lerp(GREY, weather.dull))
}

fn develop(
    mut commands: Commands,
    quality: Res<Quality>,
    camera: Single<(Entity, &mut Camera3d), With<MainCamera>>,
) {
    let (entity, mut camera) = camera.into_inner();
    camera.depth_texture_usages.0 |= TextureUsages::TEXTURE_BINDING.bits();
    if *quality > Quality::Low && !super::leaves_out("nopicture") {
        commands.entity(entity).insert(Picture::default());
    } else {
        commands.entity(entity).remove::<Picture>();
    }
}

fn follow(
    camera: Single<(&Camera, &GlobalTransform, &mut Picture)>,
    (drive, weather, storm, time): (Res<Drive>, Res<Weather>, Res<Storm>, Res<Time>),
    wheels: Query<(&WheelOf, &Transform)>,
    mut last: Local<Option<(DMat4, Vec3)>>,
    mut ground: Local<Option<f32>>,
) {
    let (camera, eye, mut picture) = camera.into_inner();
    let lens = camera.clip_from_view();
    // In twice the digits: far along the road a metre and a hair are hard to tell apart.
    let clip_from_world = lens.as_dmat4() * eye.to_matrix().as_dmat4().inverse();
    let world_from_clip = clip_from_world.inverse();
    let here = eye.translation();
    // After a jump there's nothing to blur.
    let before = last
        .filter(|(_, there)| there.distance(here) < 8.0)
        .map_or(clip_from_world, |(before, _)| before);
    let mut goal = goal(clip_from_world, eye, last.map_or(here, |(_, there)| there));
    let airflow = drive.car.speed();
    goal.w = drops(storm.rain, airflow);
    *last = Some((clip_from_world, here));

    let size = camera.logical_viewport_size().unwrap_or(Vec2::ONE);
    let sun = lens * eye.to_matrix().inverse() * sun_direction().extend(0.0);
    let bright = if sun.w > 0.01 {
        (1.0 - weather.night * 2.5).max(0.0) * (1.0 - weather.cloud).powi(2)
    } else {
        0.0
    };
    let place = sun.truncate().truncate() / sun.w.max(0.01) * Vec2::new(0.5, -0.5) + 0.5;
    let dt = time.delta_secs();
    let low = settled(&mut ground, drive.pose().translation.y, dt);
    let (up, sunward, mist) = mist(&weather, eye, here.y - low);
    // An eye opens when the sun is behind it. Towards the sun it stays: darker, the road would be lost.
    let away = eye.forward().dot(-sun_direction()).max(0.0);
    let open = (0.45 * away * (1.0 - weather.night * 2.5).max(0.0) * (1.0 - weather.cloud)).exp2();
    let shutter = if dt > 0.0 { (BLUR / dt).min(5.0) } else { 0.0 };
    // With the boost all that goes by is drawn out further, while your car stays sharp.
    let shutter = shutter * (1.0 + 1.5 * drive.car.pushed);
    let (hubs, mut axles) = turning(&wheels, &drive, SHUTTER);
    let flies = flies(storm.rain, drive.s, airflow, drive.car.pushed);
    axles.iter_mut().zip(flies).for_each(|(axle, w)| axle.w = w);
    axles[3].w = if dt > 0.0 { drive.car.pushed } else { 0.0 };
    let pose = drive.pose().to_matrix().as_dmat4();
    *picture = Picture {
        before: (before * world_from_clip).as_mat4(),
        car: (pose.inverse() * world_from_clip).as_mat4(),
        lens: Vec4::new(
            1.0 / lens.x_axis.x,
            1.0 / lens.y_axis.y,
            lens.w_axis.z,
            size.x / size.y.max(1.0),
        ),
        sun: place.extend(bright).extend(weather.night),
        goal,
        look: Vec4::new(shutter, weather.dull, open, time.elapsed_secs_wrapped()),
        from_car: (clip_from_world * pose).as_mat4(),
        hubs,
        axles,
        up,
        sunward,
        mist,
        scene: scene(camera.physical_viewport_size().unwrap_or(UVec2::ONE)),
        film: film(&weather),
    };
}

/// Where in the picture the way ends that the camera goes: what's there doesn't move. And how much we look that way.
fn goal(clip_from_world: DMat4, eye: &GlobalTransform, there: Vec3) -> Vec4 {
    let way = (eye.translation() - there).normalize_or_zero();
    let at = (clip_from_world * way.as_dvec3().extend(0.0)).as_vec4();
    let along = ((eye.forward().dot(way) - 0.75) / 0.2).clamp(0.0, 1.0);
    let place = at.truncate().truncate() / at.w.max(0.01) * Vec2::new(0.5, -0.5) + 0.5;
    place.extend(along).extend(0.0)
}

/// How many drops hit the glass: the faster one drives into the rain, the more. None below 30 km/h.
fn drops(rain: f32, speed: f32) -> f32 {
    let fast = ((speed.abs() - 8.0) / 18.0).clamp(0.0, 1.0);
    rain.clamp(0.0, 1.0) * fast
}

/// What flies by close to the camera: metres driven, how long its lines are, how bright. Dust in the
/// dry, drops in the rain; none below 60 km/h. With the boost they're most of what says "fast", but in
/// the rain there are enough lines already.
fn flies(rain: f32, s: f32, speed: f32, pushed: f32) -> [f32; 3] {
    /// A whole number of times as far as they're apart in the shader, so that nothing jumps.
    const ROUND: f32 = 32.0 * 30.0;
    let fast = ((speed.abs() - 16.0) / 22.0).clamp(0.0, 1.0);
    let dry = 1.0 - rain.clamp(0.0, 1.0);
    let long = if fast > 0.0 {
        speed.abs() * 0.035 * (1.0 + 1.2 * pushed * dry)
    } else {
        0.0
    };
    let bright = fast * (1.0 - 0.4 * dry) * (1.0 + pushed * (1.0 + 1.5 * dry));
    [s.rem_euclid(ROUND), long, bright]
}

/// Where each wheel is, how far it turns in `open` seconds, and its axle. When photo mode stops the
/// time, a wheel keeps its speed, and so its blur.
fn turning(
    wheels: &Query<(&WheelOf, &Transform)>,
    drive: &Drive,
    open: f32,
) -> ([Vec4; 4], [Vec4; 4]) {
    let (mut hubs, mut axles) = ([Vec4::ZERO; 4], [Vec4::ZERO; 4]);
    for (&WheelOf(i), at) in wheels {
        let turns = drive.car.wheels[i].spin * open;
        hubs[i] = at
            .translation
            .extend(turns.clamp(-MOST_TURNED, MOST_TURNED));
        axles[i] = (at.rotation * Vec3::X).extend(0.0);
    }
    (hubs, axles)
}

/// How high the mist lies: on the land round the road. It doesn't jump with the car.
fn settled(last: &mut Option<f32>, road: f32, dt: f32) -> f32 {
    let now = last
        .filter(|was| (was - road).abs() < 15.0)
        .map_or(road, |was| was + (road - was) * (1.0 - (-dt * 0.5).exp()));
    *last = Some(now);
    now
}

/// Mist after the rain, thickest on the ground. Its colours are those of `horizon` in light.wesl.
fn mist(weather: &Weather, eye: &GlobalTransform, high: f32) -> (Vec4, Vec4, Vec4) {
    let from_world = eye.rotation().inverse();
    let thick = if super::leaves_out("nomist") {
        0.0
    } else {
        // An even grey day has rain in the air, no warm ground that steams.
        0.021 * (0.35 + 0.65 * weather.wet) * (1.0 - 0.95 * weather.dull)
    };
    let left = (Vec3::new(-4.1, -3.5, -2.75) * weather.night).exp();
    let fair = Vec3::new(0.300, 0.285, 0.330);
    let light = fair.lerp(Vec3::new(0.125, 0.140, 0.160), weather.cloud) * left * 0.8;
    (
        (from_world * Vec3::Y).extend(high),
        (from_world * sun_direction()).extend(thick),
        light.extend((-6.5 * weather.night).exp() * (1.0 - weather.cloud) * 0.8),
    )
}

#[cfg(target_arch = "wasm32")]
mod page {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = longDetourScene)]
        pub fn scene() -> f32;
        #[wasm_bindgen(js_name = longDetourFilm)]
        pub fn film() -> Vec<f32>;
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod page {
    pub fn film() -> Vec<f32> {
        let asked = std::env::var("LONG_DETOUR_FILM").unwrap_or_default();
        asked.split(',').filter_map(|n| n.parse().ok()).collect()
    }
    pub fn scene() -> f32 {
        let asked = std::env::var("LONG_DETOUR_SCENE").ok();
        asked.and_then(|part| part.parse().ok()).unwrap_or(0.85)
    }
}
