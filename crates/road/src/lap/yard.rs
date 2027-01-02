//! The yard behind the big stand, where visitors park. It's counted from the start line: metres along
//! the track, and metres to the left of its middle.

use crate::Side;
use std::f32::consts::FRAC_PI_2;

/// The stand's back wall, from and to along the track, and how far left.
pub const WALL: (f32, f32, f32) = (-328.0, 336.0, 30.34);
/// The yard, from and to, and the fence at its far side.
pub const YARD: (f32, f32) = (-128.0, 128.0);
pub const FENCE: f32 = WALL.2 + 47.0;
/// Where one drives in, and half of how wide that is.
pub const GATE: f32 = 0.0;
pub const OPEN: f32 = 10.0;
/// The asphalt goes on through it, over the end of the road that comes there: half of how wide, and how far
/// past the fence.
pub const APRON: (f32, f32) = (8.0, 2.5);

/// The pit lane, from and to along the track, and how far right.
const PITS: (f32, f32) = (-320.0, 264.0);
const LANE: (f32, f32) = (7.5, 23.0);

/// Whether there's asphalt or concrete over the ground, `s` metres along (before the start line it's
/// negative) and `lateral` to the right: in the yard as far as its fence and a bit through
/// the gate, and in the pit lane.
pub fn is_paved(s: f32, lateral: f32) -> bool {
    let past = if (s - GATE).abs() < APRON.0 {
        APRON.1
    } else {
        0.5
    };
    let yard = (YARD.0..YARD.1).contains(&s) && (WALL.2..FENCE + past).contains(&-lateral);
    yard || (PITS.0..PITS.1).contains(&s) && (LANE.0..LANE.1).contains(&lateral)
}

/// Where it's level further out, for what stands there: from, to (metres along, and before the start
/// line they're negative), the side, and how far from the middle.
pub const YARDS: [(f32, f32, Side, f32); 3] = [
    // The main stand, and the pits with their garages: as far as no other part of the lap is nearer.
    (-330.0, 340.0, Side::Left, 42.0),
    (-330.0, 230.0, Side::Right, 50.0),
    // Where visitors park behind the stand.
    (-150.0, 150.0, Side::Left, 84.0),
];
/// Metres along, before and after that, in which it narrows again.
pub const OPENS: f32 = 50.0;

/// From one place to the next, and how many of them are taken.
pub const PLACE: f32 = 8.0 / 3.0;
const TAKEN: f32 = 0.55;

/// A visitor's car.
#[derive(Clone, Copy, Debug)]
pub struct Parked {
    /// Its middle.
    pub s: f32,
    pub left: f32,
    /// Radians to the left of the way the track goes.
    pub turn: f32,
    /// Which of the others' cars it is.
    pub looks: u32,
}

/// Two lines of them, nose to nose, and nobody in the way from the gate.
pub fn parked() -> impl Iterator<Item = Parked> {
    let many = ((YARD.1 - YARD.0) / PLACE).round() as u32;
    (0..many * 2).filter_map(|i| {
        let s = YARD.0 + ((i / 2) as f32 + 0.5) * PLACE;
        if (s - GATE).abs() < OPEN + 3.0 || any(i, 1) > TAKEN {
            return None;
        }
        // Nobody parks quite straight, and some back in.
        let (left, nose) = [(16.4, -1.0), (21.6, 1.0)][i as usize % 2];
        let back = if any(i, 3) < 0.3 { 2.0 } else { 0.0 };
        Some(Parked {
            s,
            left: WALL.2 + left + 0.5 * (any(i, 2) - 0.5),
            turn: FRAC_PI_2 * (nose + back) + 0.06 * (any(i, 4) - 0.5),
            looks: (any(i, 5) * 1000.0) as u32,
        })
    })
}

/// 0 to 1, always the same for the same two.
fn any(i: u32, k: u32) -> f32 {
    let mut n = i.wrapping_mul(0x9E37_79B9) ^ k.wrapping_mul(0x85EB_CA6B);
    n = (n ^ (n >> 15)).wrapping_mul(0x2C1B_3C6D);
    n = (n ^ (n >> 12)).wrapping_mul(0x297A_2D39);
    (n ^ (n >> 15)) as f32 / u32::MAX as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each has its place to itself, in the yard and not in the way from the gate.
    #[test]
    fn nobody_parks_in_anybody() {
        let all: Vec<_> = parked().collect();
        assert!((60..120).contains(&all.len()), "{} cars", all.len());
        for (i, a) in all.iter().enumerate() {
            assert!((a.s - GATE).abs() > OPEN && a.left < FENCE - 3.0);
            for b in &all[i + 1..] {
                assert!((a.s - b.s).abs() > 2.5 || (a.left - b.left).abs() > 4.6);
            }
        }
    }
}
