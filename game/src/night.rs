//! Evening turns into night as you drive, and the headlights come on by themselves.
//!
//! The first mile keeps its low sun. It sets in the second, the last one is driven in the dark,
//! and back at the start it's morning. N makes it night at once, and N again gives the road its
//! own time back. An hour that's chosen in the menu stays for the whole drive.

use crate::{
    camera::MainCamera,
    car_body::{Parts, headlight},
    dents::broken,
    drive::{Drive, DriveSet},
    front::{Front, Light},
    look::{CarMaterial, Weather},
    shot::Shot,
    world::TheRoad,
};
use bevy::{
    light::cluster::{ClusterConfig, ClusterZConfig, GlobalClusterSettings},
    prelude::*,
};
use road::MILE;

pub struct NightPlugin;

impl Plugin for NightPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Lamps>()
            .add_systems(PostStartup, (spawn, few_lamps))
            // By now everybody has had a say in last frame's weather, photo mode too.
            .add_systems(First, (switch, fill).chain())
            .add_systems(Update, (fall.run_if(in_play), place).after(DriveSet));
    }
}

/// Pictures have the light they're asked for, unless they show the game as it's played; the
/// yardstick and the race track have their own.
fn in_play(shot: Option<Res<Shot>>, always: Option<Res<crate::look::Always>>) -> bool {
    always.is_none() && shot.is_none_or(|shot| shot.watch)
}

/// How far the night has come after `s` metres on a road of so many miles: 0 is the low sun, 0.4 it
/// has just gone, 0.65 blue dusk, 1 night.
fn night_at(s: f32, miles: usize) -> f32 {
    // Miles from the start of this lap. A road of two miles is as dark at the end as one of three.
    let lap = miles as f32;
    let at = (s / MILE).rem_euclid(lap);
    let dawn = if s >= lap * MILE {
        1.0 - smooth(at / 0.45)
    } else {
        0.0
    };
    // Counted from the end of the lap, so that the last mile is always the dark one.
    let left = lap - at;
    let dusk = if s < 0.0 {
        0.0
    } else {
        0.65 * smooth((2.0 - left) / 0.95) + 0.35 * smooth((0.72 - left) / 0.3)
    };
    dawn.max(dusk)
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn fall(
    (time, real): (Res<Time<Virtual>>, Res<Time<Real>>),
    (front, light): (Res<Front>, Res<Light>),
    (drive, road): (Res<Drive>, Res<TheRoad>),
    keys: Res<ButtonInput<KeyCode>>,
    mut weather: ResMut<Weather>,
    mut now: Local<Option<f32>>,
    mut always: Local<bool>,
) {
    // In the menu one wants to see what one chooses, though time may stand still.
    let most = if *front != Front::Driving {
        1.4 * real.delta_secs().min(0.1)
    } else if time.is_paused() {
        // Photo mode has stopped it, and the hour is its own.
        return;
    } else {
        0.35 * time.delta_secs()
    };
    if light.is_changed() {
        *always = false;
    }
    if keys.just_pressed(KeyCode::KeyN) {
        *always = !*always;
    }
    let wanted = if *always {
        1.0
    } else {
        light.night(night_at(drive.s, road.0.len()))
    };
    // Put back on the road somewhere else, or N pressed: a few seconds, not a jump.
    let before = now.unwrap_or(wanted);
    let night = before + (wanted - before).clamp(-most, most);
    *now = Some(night);
    weather.night = night;
}

#[derive(Component)]
struct Beam(f32);
/// What's left of the sky's light on the car, so that you still see what you drive. Only Bevy's own
/// materials take it: the cars.
#[derive(Component)]
pub struct Fill;
/// Lumens at night, or under a black cloud.
const FILL: f32 = 2.4e5;

/// Lumens, in the strong light this evening is painted in.
const BRIGHT: f32 = 3.6e7;

/// How bright the headlights are now, 0..1; whether they glow by day; and which are broken.
#[derive(Resource, Default)]
struct Lamps(Option<(f32, bool, [bool; 2])>);

/// Where on the car something sits.
#[derive(Component)]
pub struct OnCar(pub Transform);

const WARM: LinearRgba = LinearRgba::rgb(1.0, 0.86, 0.62);
/// How much the glass of the lamps glows, off and on.
const GLASS: [f32; 2] = [0.7, 30.0];
/// How far they are turned up by day when the road is wet, as one drives in rain and mist: to be seen.
const BY_DAY: f32 = 0.35;

/// How much of their light one sees on the road and beside it: by day next to none, even in a storm,
/// as the sky is so much brighter. All of it once it's dusk.
fn seen(night: f32) -> f32 {
    0.12 + 0.88 * smooth((night - 0.1) / 0.45)
}

const PLACES: u32 = 512;

/// Four lamps at most: Bevy's own grid, for finding which ones light a pixel, is made for thousands,
/// and was half a megabyte of buffers made anew every frame. Every camera needs this one, as each has
/// a grid of its own, even in a frame in which it draws nothing.
pub fn small_grid() -> ClusterConfig {
    ClusterConfig::FixedZ {
        total: PLACES,
        z_slices: 8,
        z_config: ClusterZConfig::default(),
        dynamic_resizing: false,
    }
}

fn few_lamps(
    mut all: ResMut<GlobalClusterSettings>,
    camera: Single<Entity, With<MainCamera>>,
    mut commands: Commands,
) {
    commands.entity(*camera).insert(small_grid());
    // The processor finds the places of four lamps at once. On the card it took five passes for each
    // camera in every frame, by day, too, and a frame in `high` a millisecond longer on a MacBook Air M5.
    all.gpu_clustering = None;
}

fn spawn(mut commands: Commands) {
    commands.spawn((
        Fill,
        OnCar(Transform::from_xyz(-2.0, 3.5, 5.0)),
        PointLight {
            color: Color::linear_rgb(0.62, 0.78, 1.0),
            intensity: 0.0,
            range: 16.0,
            shadow_maps_enabled: false,
            ..default()
        },
    ));
    for side in [-1.0, 1.0] {
        let at = headlight() * Vec3::new(side, 1.0, 1.0) + Vec3::NEG_Z * 0.1;
        // Down a little, and each a little outwards.
        let aim = Vec3::new(0.05 * side, -0.032, -1.0);
        commands.spawn((
            Beam(side),
            OnCar(Transform::from_translation(at).looking_to(aim, Vec3::Y)),
            SpotLight {
                color: WARM.into(),
                intensity: 0.0,
                range: 140.0,
                inner_angle: 0.10,
                outer_angle: 0.56,
                shadow_maps_enabled: false,
                ..default()
            },
        ));
    }
}

fn fill(weather: Res<Weather>, mut fill: Single<&mut PointLight, With<Fill>>) {
    let dark = smooth((weather.night.max(weather.cloud) - 0.35) / 0.4);
    if (fill.intensity - dark * FILL).abs() > 0.002 * FILL {
        fill.intensity = dark * FILL;
    }
}

/// On when the sun has gone or a storm is over you, and not off again for a moment's light.
fn switch(
    // The lamps go on warming up when photo mode has stopped the game's time.
    time: Res<Time<Real>>,
    (drive, weather): (Res<Drive>, Res<Weather>),
    parts: Option<Res<Parts>>,
    mut lamps: ResMut<Lamps>,
    mut beams: Query<(&mut SpotLight, &Beam)>,
    mut materials: ResMut<Assets<CarMaterial>>,
    shot: Option<Res<Shot>>,
) {
    let Some(parts) = parts else { return };
    let was = lamps.0.map(|was| was.0);
    let [left, right, ..] = broken(&drive.wreck);
    let dark = weather.night.max(0.8 * weather.cloud);
    let on = dark > if was.unwrap_or(0.0) > 0.5 { 0.22 } else { 0.30 };
    let wanted = f32::from(u8::from(on));
    // In a picture they're already warm: how fast the computer is mustn't show in it.
    let now = match was {
        None => wanted,
        _ if shot.is_some() => wanted,
        Some(was) if (wanted - was).abs() < 0.01 => wanted,
        Some(was) => was + (wanted - was) * (1.0 - (-time.delta_secs() * 9.0).exp()),
    };
    for (mut beam, side) in &mut beams {
        let gone = if side.0 < 0.0 { left } else { right };
        let light = if gone {
            0.0
        } else {
            now * BRIGHT * seen(weather.night) * (1.0 - 0.95 * weather.dull)
        };
        if beam.intensity != light {
            beam.intensity = light;
        }
    }
    // Only when it changes: touching a material sends it to the graphics card again.
    let before = lamps.0.is_some_and(|was| was.1);
    let by_day = weather.wet > if before { 0.10 } else { 0.15 };
    let new = Some((now, by_day, [left, right]));
    if lamps.0 == new {
        return;
    }
    lamps.0 = new;
    let glass = now.max(if by_day { BY_DAY } else { 0.0 });
    if let Some(mut lens) = materials.get_mut(&parts.paints.your_lens) {
        lens.base.emissive = WARM * (GLASS[0] + (GLASS[1] - GLASS[0]) * glass);
    }
}

fn place(drive: Res<Drive>, mut places: Query<(&OnCar, &mut Transform)>) {
    let car = drive.pose();
    for (on_car, mut place) in &mut places {
        *place = car * on_car.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lamps_light_the_night_and_not_the_day() {
        assert!(seen(0.0) < 0.15);
        assert!(seen(0.3) > 0.3 && seen(0.3) < 0.7);
        assert_eq!(seen(0.6), 1.0);
    }

    #[test]
    fn a_lap_from_sunset_to_morning() {
        let at = |miles: f32| night_at(miles * MILE, 3);
        // The first mile is the one with the sun.
        for i in 0..100 {
            assert_eq!(at(i as f32 / 100.0), 0.0);
        }
        // Late dusk going into the storm, night 900 metres on, still night at the end.
        assert!((0.55..0.75).contains(&at(2.0)), "{}", at(2.0));
        assert!(at(2.25) < 0.7);
        assert!(at(2.0 + 960.0 / MILE) > 0.97);
        assert!(at(2.99) > 0.99);
        // Morning in the second lap's first mile, and evening again after it.
        assert!(at(3.01) > 0.95 && at(3.46) < 0.01 && at(3.9) < 0.01);
        assert!((0.55..0.75).contains(&at(5.0)));
        // Never a jump, on this road and longer ones.
        for miles in 2..6 {
            for i in 0..12_000 {
                let s = i as f32;
                let step = night_at(s + 1.0, miles) - night_at(s, miles);
                assert!(step.abs() < 0.006, "{step} at {s} of {miles}");
            }
        }
    }
}
