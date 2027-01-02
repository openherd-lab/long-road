//! Steam from under a bonnet that's folded into the engine: yours, and those near you. And what your
//! exhaust breathes out in the cold and wet.

use super::puffs::{Breath, Puffs, Steam};
use crate::{
    car_body::pipes,
    drive::Drive,
    look::{Weather, leaves_out},
    traffic::Others,
    world::TheRoad,
};
use bevy::prelude::*;
use car::Car;
use wreck::Wreck;

/// Farther away than this nobody sees it, in metres.
const NEAR: f32 = 70.0;
/// Puffs a second at the most, from one car.
const MOST: f32 = 12.0;
/// Where it comes out, in the car's frame.
const GRILLE: Vec3 = Vec3::new(0.0, 0.80, -1.35);

/// The middle of the radiator, and how far it's pushed in before it leaks, in metres: a tree at
/// 35 km/h.
const RADIATOR: Vec3 = Vec3::new(0.0, 0.50, -1.80);
const LEAKS: f32 = 0.2;

/// Puffs a second from a car whose radiator has been pushed in this far.
fn rate(pushed: f32) -> f32 {
    ((pushed - LEAKS) * 45.0).clamp(0.0, MOST)
}

pub fn steam(
    drive: Res<Drive>,
    others: Res<Others>,
    time: Res<Time>,
    mut puffs: ResMut<Steam>,
    mut due: Local<f32>,
) {
    let dt = time.delta_secs().min(0.1);
    let yours = (&drive.car, &drive.wreck);
    let theirs = others.0.others.iter().map(|other| &other.car);
    for (car, wreck) in std::iter::once(yours).chain(theirs.zip(&others.0.wrecks)) {
        // For a whole car this is all it costs.
        if wreck.version() == 0 || car.pos.distance_squared(drive.car.pos) > NEAR * NEAR {
            continue;
        }
        *due += rate(wreck.folded_at(RADIATOR).length()) * dt;
        if *due >= 1.0 {
            *due -= 1.0;
            puff(&mut puffs.0, car, wreck);
        }
    }
}

fn puff(puffs: &mut Puffs, car: &Car, wreck: &Wreck) {
    let (origin, turn) = car.model();
    let at = origin + turn * (GRILLE + wreck.folded_at(GRILLE));
    puffs.rise(at, car.vel);
}

/// Breaths a second out of both pipes, at this speed in m/s: the wind soon tears them apart.
fn breaths(speed: f32) -> f32 {
    11.0 * (1.0 - speed / 14.0).clamp(0.0, 1.0)
}

/// What the exhaust breathes out, seen while the car stands or rolls in wet air.
pub fn breath(
    (drive, road, weather): (Res<Drive>, Res<TheRoad>, Res<Weather>),
    time: Res<Time>,
    mut breath: ResMut<Breath>,
    (mut due, mut left): (Local<f32>, Local<bool>),
    mut without: Local<Option<bool>>,
) {
    let wet = weather.wet.max(road.0.storm(drive.s));
    let car = &drive.car;
    let rate = breaths(car.vel.length());
    if drive.empty || wet < 0.3 || rate <= 0.0 {
        return;
    }
    if *without.get_or_insert_with(|| leaves_out("nobreath")) {
        return;
    }
    // An idling engine doesn't breathe evenly: with even puffs it would be a veil.
    let uneven = 1.0 + 0.9 * (time.elapsed_secs() * 7.3).sin() * (time.elapsed_secs() * 2.9).sin();
    *due += rate * uneven * time.delta_secs().min(0.1);
    let pose = drive.pose();
    let (pipe, out) = pipes();
    while *due >= 1.0 {
        *due -= 1.0;
        *left = !*left;
        let side = Vec3::new(if *left { -1.0 } else { 1.0 }, 1.0, 1.0);
        breath.0.breathe(
            pose.transform_point(pipe * side),
            pose.rotation * (out * side),
            car.vel,
            // Under a storm's clouds there's little light for it to catch.
            (0.42 + 0.15 * car.throttle) * (1.0 - 0.6 * weather.cloud * (1.0 - weather.dull)),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_exhaust_is_seen_standing_and_not_at_speed() {
        assert!(breaths(0.0) > 8.0);
        assert!(breaths(30.0) <= 0.0);
    }

    #[test]
    fn a_worse_wreck_steams_more_and_a_whole_car_not_at_all() {
        assert_eq!(rate(0.0), 0.0);
        assert_eq!(rate(0.09), 0.0, "a tree at 20 km/h");
        assert!(rate(0.3) > 0.0 && rate(0.3) < rate(0.41) && rate(1.0) <= MOST);
    }
}
