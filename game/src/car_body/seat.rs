//! Where whoever drives sits, and the steering wheel: one sees both through the windows.

use super::{
    cabin::STEEL,
    coupe::BLACK,
    model::{Which, which},
    parts::Parts,
    shape::{Shape, hex, steel},
};
use crate::drive::Drive;
use bevy::prelude::*;
use std::f32::consts::TAU;

/// What's round whoever drives, in the car.
#[derive(Clone, Copy)]
pub struct Seat {
    /// Their eyes, and where their feet would be if they stood up.
    pub eye: Vec3,
    pub feet: Vec3,
    /// Where the camera on the bonnet is: before the windscreen, or just over it.
    pub bonnet: Vec3,
    /// The middle of the steering wheel, how far it leans towards them, and how large it is.
    wheel: Vec3,
    lean: f32,
    rim: f32,
    /// How far the knees are bent, radians. In a low car the legs are nearly straight.
    pub knees: f32,
}

/// Right for every low car.
const OVER: Vec3 = Vec3::new(0.0, 1.12, -0.35);

/// In the coupe made in code, which others drive too.
pub const OURS: Seat = Seat {
    eye: Vec3::new(-0.33, 1.085, 0.17),
    feet: Vec3::new(-0.33, -0.51, 0.04),
    bonnet: OVER,
    wheel: Vec3::new(-0.33, 0.905, -0.10),
    lean: -0.42,
    rim: RIM,
    knees: 0.35,
};

const IRONVALE: Seat = Seat {
    eye: Vec3::new(-0.3635, 0.965, 0.17),
    feet: Vec3::new(-0.3635, -0.63, 0.04),
    bonnet: OVER,
    wheel: Vec3::new(-0.3635, 0.7085, -0.103),
    lean: -0.452,
    rim: 0.170,
    knees: 0.05,
};

const HOWL: Seat = Seat {
    eye: Vec3::new(-0.3147, 1.0, -0.02),
    feet: Vec3::new(-0.3147, -0.60, -0.12),
    bonnet: Vec3::new(0.0, 1.24, -0.72),
    wheel: Vec3::new(-0.3147, 0.766, -0.416),
    lean: -0.2618,
    rim: 0.170,
    knees: 0.05,
};

const RACER: Seat = Seat {
    eye: Vec3::new(-0.35, 0.87, 0.25),
    feet: Vec3::new(-0.35, -0.72, 0.1),
    bonnet: OVER,
    wheel: Vec3::new(-0.35, 0.625, -0.27),
    lean: -0.3,
    rim: 0.15,
    knees: 0.05,
};

pub fn seat() -> &'static Seat {
    match which() {
        Which::Ironvale => &IRONVALE,
        Which::Howl => &HOWL,
        Which::Racer => &RACER,
        Which::Ours | Which::Concept => &OURS,
    }
}

const RIM: f32 = 0.155;
/// How much further the steering wheel turns than the front wheels do.
const GEARING: f32 = 5.0;

impl Seat {
    /// The rim, 1 long from its middle: turned with the front wheels, by at most `most` radians.
    pub fn rim(&self, steer: f32, most: f32) -> Transform {
        let turn = (steer * GEARING).clamp(-most, most);
        self.turned(turn / GEARING)
            .with_scale(Vec3::splat(self.rim))
    }

    /// The steering wheel, when the front wheels point `steer` radians to the right.
    fn turned(&self, steer: f32) -> Transform {
        Transform::from_translation(self.wheel).with_rotation(
            Quat::from_rotation_x(self.lean) * Quat::from_rotation_z(-steer * GEARING),
        )
    }
}

#[derive(Component)]
pub struct SteeringWheel;

pub fn wheel() -> Shape {
    let mut s = Shape {
        colour: hex(BLACK),
        ..default()
    };
    let at = |turn: f32, r: f32| Vec3::new(r * turn.sin(), r * turn.cos(), 0.0);
    // Made lying down and then stood up: a tube that climbs has a seam where it's steepest.
    // It overlaps itself by a piece at each end.
    let ring = |s: &mut Shape, r: f32, thick: f32, sides: usize| {
        let first = s.positions.len();
        let round: Vec<Vec3> = (-1..=41)
            .map(|i| at(TAU * i as f32 / 40.0, r))
            .map(|p| Vec3::new(p.x, 0.0, -p.y))
            .collect();
        s.tube(&round, thick, sides);
        let (places, normals) = (&mut s.positions[first..], &mut s.normals[first..]);
        for corner in places.iter_mut().chain(normals) {
            *corner = [corner[0], -corner[2], corner[1]];
        }
    };
    ring(&mut s, RIM, 0.0125, 10);
    s.ellipsoid(Vec3::ZERO, Vec3::new(0.036, 0.036, 0.017));
    s.colour = steel(STEEL);
    ring(&mut s, 0.037, 0.003, 6);
    // One sees by them how far it's turned. Two point a little up: the lower half is out of sight.
    for turn in [0.19, 0.5, 0.81] {
        // Each is a pair of wires, closer together at the hub.
        for side in [-1.0, 1.0] {
            let aside = at(TAU * (turn + 0.25), side);
            let ends = [
                at(TAU * turn, 0.034) + aside * 0.006,
                at(TAU * turn, RIM) + aside * 0.010,
            ];
            s.tube(&ends, 0.0036, 6);
        }
    }
    s
}

/// The same where it is in the car while that goes straight on, for those nobody looks out of.
pub fn wheel_in_place() -> Shape {
    let (mut s, at) = (wheel(), OURS.turned(0.0));
    for p in &mut s.positions {
        *p = (at * Vec3::from(*p)).to_array();
    }
    for n in &mut s.normals {
        *n = (at.rotation * Vec3::from(*n)).to_array();
    }
    s
}

pub fn furnish(car: &mut ChildSpawnerCommands, parts: &mut Parts, meshes: &mut Assets<Mesh>) {
    car.spawn((
        SteeringWheel,
        Mesh3d(meshes.add(parts.steering.take().unwrap_or_else(wheel).mesh())),
        MeshMaterial3d(parts.paints.yours[1].clone()),
        seat().turned(0.0),
    ));
}

pub fn handle(drive: Res<Drive>, mut wheel: Single<&mut Transform, With<SteeringWheel>>) {
    let wheels = &drive.car.wheels;
    wheel.set_if_neq(seat().turned((wheels[0].steer + wheels[1].steer) / 2.0));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::car_body::packed::Packed;

    #[test]
    fn the_wheel_turns_the_way_the_car_does() {
        for seat in [OURS, IRONVALE, HOWL] {
            // To the right, the top of the wheel goes to the right. It faces the driver.
            let top = seat.turned(0.1) * (Vec3::Y * seat.rim);
            assert!(top.x > seat.wheel.x + 0.02 && top.y > seat.wheel.y, "{top}");
            assert!((seat.turned(0.0).rotation * Vec3::Z).dot(seat.eye - seat.wheel) > 0.0);
            // Below the eyes: it doesn't hide the road.
            assert!(top.y + 0.02 < seat.eye.y);
        }
    }

    /// The pickup's cab is high and far ahead: its roof once covered half the picture.
    #[test]
    fn the_camera_on_the_bonnet_is_outside() {
        let cars: [(Seat, &'static [u8]); 3] = [
            (HOWL, include_bytes!("../../assets/car/howl.bin")),
            (IRONVALE, include_bytes!("../../assets/car/ironvale.bin")),
            (RACER, include_bytes!("../../assets/car/racer.bin")),
        ];
        for (seat, file) in cars {
            let (mut packed, eye) = (Packed(file), seat.bonnet);
            // The body, before the wheels, the doors and what's under them.
            for _ in 0..4 {
                let near = packed
                    .shape()
                    .positions
                    .into_iter()
                    .filter(|p| p[0].abs() < 0.35 && (p[2] - eye.z).abs() < 0.08);
                let top = near.map(|p| p[1]).fold(0.0, f32::max);
                assert!(top + 0.03 < eye.y, "{top} m high at {eye}");
            }
        }
    }
}
