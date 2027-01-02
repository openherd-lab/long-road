//! Where somebody at the roadside would stand to see a crash again.

use crate::world::TheRoad;
use bevy::prelude::*;
use car::Ground;

/// So far the middle of the car stays away from whoever watches, metres.
const ROOM: f32 = 3.4;

/// How far to one side of the car as it crashes, and how far ahead of it. The last are the best.
const SPOTS: [(f32, f32); 8] = [
    (-8.0, -3.0),
    (8.0, -3.0),
    (-7.0, 3.0),
    (7.0, 3.0),
    (5.2, -0.5),
    (-5.2, -0.5),
    (4.6, 1.6),
    (-4.6, 1.6),
];

/// Ahead and to one side, where nothing is in the way. And out of the way of the car itself: the
/// tape knows where it goes, `path`.
pub fn stand(car: Transform, path: impl Iterator<Item = Vec3> + Clone, road: &TheRoad) -> Vec3 {
    let forward = car.forward().with_y(0.0).normalize_or(Vec3::NEG_Z);
    let right = forward.cross(Vec3::Y);
    let free = |spot: Vec3| {
        let between = (1..=6).map(|i| spot.lerp(car.translation, i as f32 * 0.1));
        between
            .filter(|p| road.solid(*p, 0.35).is_none_or(|hit| hit.1 <= 0.0))
            .count()
    };
    let clear = |spot: Vec3| {
        let near = path.clone().map(|at| at.xz().distance(spot.xz()));
        near.fold(ROOM, f32::min) >= ROOM
    };
    let spots = SPOTS.map(|(aside, ahead)| {
        let spot = car.translation + right * aside + forward * ahead;
        // Not under a lake.
        let lake = road.water(spot.x, spot.z).unwrap_or(f32::MIN);
        spot.with_y(road.at(spot.x, spot.z).height.max(lake) + 1.35)
    });
    // The last of the best.
    spots
        .into_iter()
        .max_by_key(|spot| (clear(*spot), free(*spot)))
        .unwrap_or(car.translation)
}

#[cfg(test)]
mod tests {
    use super::*;
    use robot::crash::{Crash, Kind};

    #[test]
    fn nobody_stands_where_the_car_goes() {
        let road = TheRoad::default();
        let crash = Crash::find(Kind::Tree, &road.0, 300.0).expect("a place for it");
        let (place, turn) = crash.car(&road.0, &car::PICKUP).model();
        let car = Transform::from_translation(place).with_rotation(turn);
        // Straight on, and off to either side.
        for aside in [-0.8, -0.4, 0.0, 0.4, 0.8] {
            let way = *car.forward() + car.right() * aside;
            let path = (-80..80).map(|i| car.translation + way * i as f32 * 0.25);
            let spot = stand(car, path.clone(), &road);
            let near = path.map(|at| at.xz().distance(spot.xz()));
            assert!(near.fold(f32::MAX, f32::min) >= ROOM, "{aside}");
            assert!(spot.distance(car.translation) < 10.0);
        }
    }
}
