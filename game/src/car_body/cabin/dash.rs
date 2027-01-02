//! The dashboard, with its dials, its radio and the column the steering wheel is on.

use super::{PLASTIC, STEEL, ball, smooth};
use crate::car_body::shape::{Shape, hex, plastic, round, rubber, steel};
use bevy::prelude::*;
use std::f32::consts::{PI, TAU};

/// The dials: what the end of each one stands for, km/h and engine turns a minute.
pub const DIALS: [(f32, f32); 2] = [(-0.386, 220.0), (-0.274, 8000.0)];
const DIAL: f32 = 0.049;
pub const DIAL_Y: f32 = 0.968;
pub const DIAL_Z: f32 = -0.245;
/// The engine shouldn't turn faster than this share of its dial.
const RED: f32 = 0.80;
/// From straight down on the left, over the top, to down on the right.
const SWEEP: f32 = 1.5 * PI;

/// The small ones in the middle: fuel and water. They stand still.
const SMALL: [(f32, [&str; 3]); 2] = [(-0.042, ["E", "F", "FUEL"]), (0.042, ["C", "H", "WATER"])];
const SMALL_Y: f32 = 0.868;
const SMALL_R: f32 = 0.026;
const RADIO: Vec3 = Vec3::new(0.0, 0.782, FACE + 0.006);
/// Where the dashboard faces you, and how high that face is.
const FACE: f32 = -0.262;

/// Which way a dial shows `share` of its most: radians to the right of up.
fn points(share: f32) -> f32 {
    SWEEP * (share - 0.5)
}

fn round_about(turn: f32, r: f32) -> Vec3 {
    Vec3::new(r * turn.sin(), r * turn.cos(), 0.0)
}

pub fn dashboard(matte: &mut Shape, paint: &mut Shape) {
    board(matte);
    strip(matte, paint);
    hood(matte);
    for (x, _) in DIALS {
        dial(matte, Vec3::new(x, DIAL_Y, DIAL_Z), DIAL);
    }
    red(matte);
    for (x, _) in SMALL {
        dial(matte, Vec3::new(x, SMALL_Y, FACE + 0.005), SMALL_R);
    }
    for x in [-0.60, 0.60] {
        vent(matte, Vec3::new(x, 0.862, FACE + 0.004));
    }
    radio(matte);
    column(matte);
    mirror(matte);
    pedals(matte);
}

/// From the windscreen back, over the edge, and down to the knees.
fn board(s: &mut Shape) {
    /// How far back from the glass, as a share, and how high; then metres along the car.
    const TOP: [(f32, f32); 4] = [(0.0, 0.878), (0.3, 0.902), (0.7, 0.922), (0.9, 0.926)];
    const FRONT: [(f32, f32); 12] = [
        (-0.240, 0.922),
        (-0.233, 0.914),
        (-0.236, 0.904),
        (-0.258, 0.898),
        (FACE, 0.890),
        (FACE, 0.840),
        (FACE, 0.752),
        (-0.258, 0.744),
        (-0.256, 0.735),
        (-0.270, 0.722),
        (-0.34, 0.70),
        (-0.70, 0.715),
    ];
    s.colour = plastic(PLASTIC);
    const ACROSS: usize = 29;
    let rows = TOP.len() + FRONT.len();
    s.grid(rows, ACROSS, Vec3::new(0.0, 0.8, -0.45), |r, c| {
        let share = 2.0 * c as f32 / (ACROSS - 1) as f32 - 1.0;
        // Under the windows it reaches out to the doors.
        let y = if r < TOP.len() {
            TOP[r].1
        } else {
            FRONT[r - TOP.len()].1
        };
        let x = share * (0.716 + 0.058 * smooth(0.87, 0.75, y));
        let glass = 0.38 - 1.02 * round(x / 0.735, 5.0);
        // It comes towards you at both ends.
        let bow = 0.03 * (x / 0.72).powi(4);
        let (z, y) = if r < TOP.len() {
            (glass + (-0.245 + bow - glass) * TOP[r].0, TOP[r].1)
        } else {
            let (z, y) = FRONT[r - TOP.len()];
            (z + bow, y)
        };
        Vec3::new(x, y, z)
    });
}

/// Painted metal across its face, as it was done in the sixties, with a line of chrome under it,
/// and the glove box.
fn strip(s: &mut Shape, paint: &mut Shape) {
    let on = |x: f32, y: f32| Vec3::new(x, y, FACE + 0.003 + 0.03 * (x / 0.72).powi(4));
    paint.grid(6, 33, Vec3::new(0.0, 0.8, -0.6), |r, c| {
        let y = [0.815, 0.817, 0.822, 0.882, 0.887, 0.889][r];
        let edge = [-0.003, 0.0, 0.002, 0.002, 0.0, -0.003][r];
        on(-0.715 + 1.43 * c as f32 / 32.0, y) + Vec3::Z * edge
    });
    s.colour = steel(STEEL);
    let line: Vec<Vec3> = (0..=32)
        .map(|i| on(-0.715 + 1.43 * i as f32 / 32.0, 0.811))
        .collect();
    s.tube(&line, 0.003, 6);
    // The glove box.
    s.colour = hex(0x050506);
    let corners = [
        (0.17, 0.800),
        (0.53, 0.800),
        (0.53, 0.757),
        (0.17, 0.757),
        (0.17, 0.800),
    ];
    let seam = corners.map(|(x, y)| on(x, y) - Vec3::Z * 0.003);
    for side in seam.windows(2) {
        s.tube(side, 0.0016, 4);
    }
    s.colour = steel(STEEL);
    ball(s, on(0.35, 0.788), Vec3::new(0.014, 0.005, 0.007));
}

/// Over the dials, against the sun: an arch with a rounded edge, that runs out to the front.
fn hood(s: &mut Shape) {
    s.colour = plastic(PLASTIC);
    // Where, how large, and how high.
    const ROWS: [(f32, f32, f32); 10] = [
        (-0.262, 0.90, 1.0),
        (-0.215, 0.935, 1.0),
        (-0.203, 0.95, 1.0),
        (-0.198, 0.97, 1.0),
        (-0.203, 0.99, 1.0),
        (-0.215, 1.0, 1.0),
        (-0.28, 1.0, 0.98),
        (-0.36, 0.99, 0.84),
        (-0.44, 0.96, 0.50),
        (-0.52, 0.92, 0.0),
    ];
    const LOW: f32 = 0.905;
    const HIGH: f32 = 0.125;
    let middle = (DIALS[0].0 + DIALS[1].0) / 2.0;
    let arch = |r: usize, c: usize| {
        let (z, size, high) = ROWS[r];
        let (sin, cos) = (PI * c as f32 / 32.0).sin_cos();
        let boxy = |v: f32| v.signum() * v.abs().powf(0.55);
        let x = middle + 0.138 * size * boxy(cos);
        // Its sides lean back.
        let lean = if r < 7 {
            0.045 * (1.0 - boxy(sin))
        } else {
            0.0
        };
        Vec3::new(x, LOW + HIGH * (size * high) * boxy(sin), z - lean)
    };
    s.grid(ROWS.len(), 33, Vec3::new(middle, LOW, -0.3), arch);
    // What the dials are set in.
    s.colour = hex(0x101012);
    s.grid(2, 33, Vec3::new(middle, LOW, -1.0), |r, c| {
        let edge = arch(0, c);
        let low = Vec3::new(edge.x, LOW - 0.01, DIAL_Z - 0.002);
        if r == 0 {
            edge.with_z(DIAL_Z - 0.002)
        } else {
            low
        }
    });
}

/// A black face in a ring of chrome.
fn dial(s: &mut Shape, at: Vec3, size: f32) {
    s.colour = hex(0x060607);
    s.grid(2, 33, at - Vec3::Z, |r, c| {
        at + round_about(TAU * c as f32 / 32.0, r as f32 * size)
    });
    s.colour = steel(STEEL);
    let ring = |r: f32, off: f32| -> Vec<Vec3> {
        (-1..=25)
            .map(|i| at + round_about(TAU * i as f32 / 24.0, r) + Vec3::Z * off)
            .collect()
    };
    s.tube(&ring(size, 0.002), 0.0028, 4);
}

/// A round one, with a ball in it that turns.
fn vent(s: &mut Shape, at: Vec3) {
    dial(s, at, 0.030);
    s.colour = plastic(PLASTIC);
    ball(s, at, Vec3::new(0.024, 0.024, 0.010));
    for up in [-0.011, 0.0, 0.011] {
        let wide = (0.024f32.powi(2) - up * up).sqrt() * 0.85;
        let from = at + Vec3::new(-wide, up, 0.009);
        s.tube(&[from, from + Vec3::X * 2.0 * wide], 0.0022, 4);
    }
}

fn radio(s: &mut Shape) {
    s.colour = steel(STEEL);
    s.cuboid(RADIO, Vec3::new(0.190, 0.046, 0.010));
    s.colour = hex(0x08090a);
    s.cuboid(RADIO + Vec3::Z * 0.003, Vec3::new(0.110, 0.034, 0.010));
    for x in [-0.075, 0.075] {
        let at = RADIO + Vec3::new(x, 0.0, 0.012);
        s.colour = plastic(PLASTIC);
        ball(s, at, Vec3::new(0.0135, 0.0135, 0.014));
        s.colour = steel(STEEL);
        ball(s, at + Vec3::Z * 0.008, Vec3::new(0.008, 0.008, 0.007));
    }
}

/// Where the inner mirror is, and which way it looks: at whoever drives, past their head.
pub const MIRROR: Vec3 = Vec3::new(0.0, 1.150, -0.135);
pub fn mirror_looks() -> Quat {
    Quat::from_euler(EulerRot::YXZ, -0.38, -0.06, 0.0)
}

/// Its shape, `size` of its half width and height, `off` metres in front of its middle.
pub fn mirror_at(turn: f32, size: f32, off: f32) -> Vec3 {
    let (sin, cos) = turn.sin_cos();
    let boxy = |v: f32| v.signum() * v.abs().powf(0.5);
    let flat = Vec3::new(0.108 * boxy(cos), 0.030 * boxy(sin), 0.0) * size;
    MIRROR + mirror_looks() * (flat + Vec3::Z * off)
}

/// Its back and its foot. The glass is chrome, see ../coupe.rs.
fn mirror(s: &mut Shape) {
    s.colour = plastic(PLASTIC);
    const ROWS: [(f32, f32); 6] = [
        (0.96, 0.001),
        (1.0, 0.004),
        (1.04, 0.0),
        (1.0, -0.014),
        (0.75, -0.024),
        (0.0, -0.028),
    ];
    s.grid(ROWS.len(), 25, MIRROR, |r, c| {
        mirror_at(TAU * c as f32 / 24.0, ROWS[r].0, ROWS[r].1)
    });
    let foot = Vec3::new(0.0, 1.205, -0.10);
    s.tube(&[mirror_at(0.0, 0.0, -0.02), foot], 0.006, 8);
    ball(s, foot, Vec3::new(0.02, 0.01, 0.02));
}

/// From the steering wheel to under the dashboard, with a lever on each side of it.
fn column(s: &mut Shape) {
    let (hub, away) = stalk();
    s.colour = plastic(PLASTIC);
    s.bar(
        &[hub + away * 0.02, hub + away * 0.05, hub + away * 0.30],
        14,
        |i| Vec2::splat([0.022, 0.032, 0.036][i]),
    );
    s.colour = steel(STEEL);
    for side in [-1.0, 1.0] {
        let from = hub + away * 0.055 + Vec3::X * side * 0.03;
        let tip = from + Vec3::new(side * 0.085, 0.015, 0.015);
        s.colour = steel(STEEL);
        s.tube(&[from, tip], 0.0035, 6);
        s.colour = plastic(PLASTIC);
        ball(s, tip, Vec3::new(0.016, 0.006, 0.006));
    }
}

/// The middle of the steering wheel, and which way its column goes from there.
fn stalk() -> (Vec3, Vec3) {
    let wheel = crate::car_body::OURS.rim(0.0, 1.0);
    (wheel.translation, wheel.rotation * Vec3::NEG_Z)
}

/// Clutch, brake, accelerator.
fn pedals(s: &mut Shape) {
    let pads = [
        (-0.43, 0.065, 0.055),
        (-0.335, 0.070, 0.055),
        (-0.235, 0.045, 0.105),
    ];
    for (x, wide, high) in pads {
        let at = Vec3::new(x, 0.425, -0.835);
        s.colour = steel(STEEL);
        s.tube(&[Vec3::new(x, 0.68, -0.74), at.with_y(0.50), at], 0.007, 6);
        s.colour = rubber(0x0e0e0f);
        s.cuboid(at + Vec3::Z * 0.008, Vec3::new(wide, high, 0.014));
        s.colour = steel(STEEL);
        for rib in [-0.3, 0.0, 0.3] {
            s.cuboid(
                at + Vec3::new(0.0, rib * high, 0.015),
                Vec3::new(wide * 0.86, 0.004, 0.003),
            );
        }
    }
}

/// A flat line that faces you.
fn stroke(s: &mut Shape, path: &[Vec3], half: f32) {
    for ends in path.windows(2) {
        let way = (ends[1] - ends[0]).normalize_or(Vec3::X);
        let side = Vec3::new(-way.y, way.x, 0.0) * half;
        // A little longer, so that corners close.
        let (a, b) = (ends[0] - way * half * 0.5, ends[1] + way * half * 0.5);
        s.grid(2, 2, a - Vec3::Z, |r, c| {
            (if r == 0 { a } else { b }) + side * (2.0 * c as f32 - 1.0)
        });
    }
}

/// Where the engine turns too fast, red on its dial.
fn red(s: &mut Shape) {
    s.colour = hex(0xb02414);
    let at = Vec3::new(DIALS[1].0, DIAL_Y, DIAL_Z + 0.0006);
    let arc: Vec<Vec3> = (0..=10)
        .map(|i| at + round_about(points(RED + (1.0 - RED) * i as f32 / 10.0), 0.0435))
        .collect();
    stroke(s, &arc, 0.002);
}
