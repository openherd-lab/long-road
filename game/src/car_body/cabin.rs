//! The coupe's cabin: floor, walls, ceiling, seats and dashboard. All of it is there for whoever
//! looks in through a window or an open door, and for you at the wheel.
//!
//! Sizes come from whoever sits in it, see `Place::coupe` in ../drivers.rs: their knees are at
//! z = -0.37, their ankles at z = -0.76, and they lean back by 20 degrees.

mod card;
mod dash;
mod light;
mod seats;

pub use card::card;
pub use dash::{MIRROR, mirror_at, mirror_looks};
pub use light::Light;

use super::{
    ARCH,
    shape::{Shape, carpet, cloth, leather, plastic, steel},
    skin::{deck_at, flank_x, from_wheel},
};
use bevy::prelude::*;

/// The colours, by what it is.
pub const LEATHER: u32 = 0x8a5630;
pub const PLASTIC: u32 = 0x1b1a19;
pub const CARPET: u32 = 0x2a2624;
pub const LINING: u32 = 0x5d564c;
pub const STEEL: u32 = 0x9c9c98;

/// The top of the carpet, and where the cabin ends: at the feet, and behind the back seat.
const FLOOR: f32 = 0.280;
const FEET: f32 = -0.90;
const BOOT: f32 = 1.40;
/// Half the width between its side walls, metres, and between the wheel arches.
const WIDE: f32 = 0.725;
const BETWEEN: f32 = 0.47;
/// The inside of the cabin faces this.
const MIDDLE: Vec3 = Vec3::new(0.0, 0.62, 0.2);

/// All of it but the walls round the windows, and the painted strip on the dashboard.
pub fn furnish(matte: &mut Shape, paint: &mut Shape) {
    floor(matte);
    for side in [1.0, -1.0] {
        walls(matte, side);
    }
    console(matte);
    seats::all(matte);
    dash::dashboard(matte, paint);
}

/// A surface one looks at from the middle of the cabin.
fn facing(s: &mut Shape, [rows, cols]: [usize; 2], at: impl Fn(f32, f32) -> Vec3) {
    let first = s.normals.len();
    let triangles = s.indices.len();
    let share = |i: usize, of: usize| i as f32 / (of - 1) as f32;
    s.grid(rows, cols, MIDDLE, |r, c| {
        at(share(r, rows), share(c, cols))
    });
    for n in &mut s.normals[first..] {
        *n = n.map(|v| -v);
    }
    for triangle in s.indices[triangles..].as_chunks_mut::<3>().0 {
        triangle.swap(1, 2);
    }
}

/// Something small and round, of few triangles.
fn ball(s: &mut Shape, centre: Vec3, size: Vec3) {
    s.grid(6, 11, centre, |r, c| {
        let (sin, cos) = (std::f32::consts::PI * r as f32 / 5.0).sin_cos();
        let (out, along) = (std::f32::consts::TAU * (c % 10) as f32 / 10.0).sin_cos();
        centre + Vec3::new(sin * along, sin * out, cos) * size
    });
}

pub fn smooth(from: f32, to: f32, v: f32) -> f32 {
    let t = ((v - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How far out the side wall is: it steps in over the wheels.
fn wall(z: f32, y: f32) -> f32 {
    let clear = smooth(ARCH + 0.02, ARCH + 0.07, from_wheel(z, y));
    BETWEEN + (WIDE - BETWEEN) * clear
}

/// A point on it, `up` from 0 to 1: it ends under the body's skin.
fn beside(z: f32, up: f32) -> Vec3 {
    let top = (deck_at(z, WIDE).y - 0.035).min(0.845);
    let y = 0.27 + (top - 0.27) * up;
    Vec3::new(wall(z, y), y, z)
}

fn floor(s: &mut Shape) {
    s.colour = carpet(CARPET);
    // From under the dashboard down to the toes, along the floor, and up before the back seat.
    const PROFILE: [(f32, f32); 11] = [
        (-0.66, 0.74),
        (-0.76, 0.67),
        (-0.87, 0.60),
        (FEET, 0.53),
        (FEET, 0.45),
        (-0.84, 0.335),
        (-0.79, 0.29),
        (-0.74, FLOOR),
        (0.0, FLOOR),
        (0.66, FLOOR),
        (BOOT, FLOOR),
    ];
    facing(s, [PROFILE.len(), 9], |r, c| {
        let (z, y) = PROFILE[(r * (PROFILE.len() - 1) as f32).round() as usize];
        Vec3::new(WIDE * (2.0 * c - 1.0), y, z)
    });
}

fn walls(s: &mut Shape, side: f32) {
    let flip = Vec3::new(side, 1.0, 1.0);
    // Beside the feet.
    s.colour = carpet(CARPET);
    facing(s, [5, 6], |r, c| beside(FEET + 0.40 * c, r) * flip);
    // The sill, from under the door over its edge and down to the floor.
    s.colour = plastic(PLASTIC);
    const SILL: [(f32, f32); 7] = [
        (0.0, 0.286),
        (0.25, 0.300),
        (0.60, 0.302),
        (0.90, 0.300),
        (0.97, 0.296),
        (1.0, 0.286),
        (1.0, 0.270),
    ];
    facing(s, [SILL.len(), 12], |r, c| {
        let (inwards, y) = SILL[(r * 6.0).round() as usize];
        let z = -0.56 + 1.08 * c;
        let out = flank_x(z, 0.29) - 0.012;
        Vec3::new(out + (0.665 - out) * inwards, y, z) * flip
    });
    // Beside the back seat, and over the wheel.
    s.colour = leather(LEATHER);
    facing(s, [10, 15], |r, c| {
        beside(0.44 + (BOOT - 0.44) * c, r) * flip
    });
    // The edge towards the door.
    s.colour = plastic(PLASTIC);
    for (z, out) in [(-0.50, 0.03), (0.445, 0.03)] {
        s.cuboid(
            Vec3::new(0.735 + out / 2.0, 0.52, z) * flip,
            Vec3::new(0.07, 0.49, 0.016),
        );
    }
    // The shelf under the rear window, and the trim along the windows' lower edge.
    s.colour = cloth(LINING);
    facing(s, [5, 9], |r, c| {
        let edge = super::skin::cabin(4.0 - 0.95 * c, 0.0) * Vec3::new(0.96, 1.0, 0.985);
        let front = Vec3::new(0.70 * c, 0.835, 1.17);
        (edge.with_y(0.856) + (front - edge.with_y(0.856)) * r) * flip
    });
}

/// Over the gearbox, between the seats: with the lever and the handbrake.
fn console(s: &mut Shape) {
    s.colour = carpet(CARPET);
    // How far back, how high, and how wide on each side.
    const ALONG: [(f32, f32, f32); 8] = [
        (-0.90, 0.60, 0.17),
        (-0.62, 0.56, 0.15),
        (-0.36, 0.50, 0.115),
        (-0.20, 0.462, 0.105),
        (0.05, 0.455, 0.10),
        (0.34, 0.455, 0.10),
        (0.60, 0.40, 0.095),
        (0.80, 0.36, 0.09),
    ];
    s.grid(ALONG.len(), 17, Vec3::new(0.0, 0.3, 0.0), |r, c| {
        let (z, high, wide) = ALONG[r];
        let (sin, cos) = (std::f32::consts::PI * c as f32 / 16.0).sin_cos();
        let boxy = |v: f32| v.signum() * v.abs().powf(0.45);
        Vec3::new(wide * boxy(cos), 0.27 + (high - 0.27) * boxy(sin), z)
    });
    // A plate of brushed metal round the lever's gaiter.
    s.colour = steel(STEEL);
    s.cuboid(Vec3::new(0.0, 0.463, -0.085), Vec3::new(0.125, 0.006, 0.17));
    s.colour = plastic(PLASTIC);
    s.grid(5, 21, Vec3::new(0.0, 0.47, -0.10), |r, c| {
        let (sin, cos) = (std::f32::consts::TAU * c as f32 / 20.0).sin_cos();
        // It falls in folds.
        let up = r as f32 / 4.0;
        let wide = 0.044 * (1.0 - up).powf(0.7) + 0.009 + 0.003 * (1.0 - r as f32 % 2.0);
        Vec3::new(wide * cos, 0.465 + 0.06 * up, -0.10 + wide * sin)
    });
    s.colour = steel(STEEL);
    let knob = Vec3::new(0.0, 0.625, -0.085);
    s.tube(&[Vec3::new(0.0, 0.50, -0.10), knob], 0.006, 8);
    s.colour = plastic(PLASTIC);
    ball(s, knob, Vec3::new(0.021, 0.024, 0.021));
    // The handbrake lies there, its button at the front.
    let brake = [
        Vec3::new(0.035, 0.455, 0.32),
        Vec3::new(0.035, 0.49, 0.25),
        Vec3::new(0.035, 0.515, 0.13),
    ];
    s.tube(&brake, 0.013, 8);
    s.colour = steel(STEEL);
    ball(s, brake[2], Vec3::new(0.009, 0.009, 0.014));
}
