//! The side road up to the race track, where this world has one: strips like the long road's, each in
//! the slab where its middle lies.

use super::{ACROSS, ALONG, Lie, Sheet};
use crate::look::ground::SLAB;
use bevy::prelude::*;
use road::{HALF_WIDTH, Road, Way};

/// Metres of it in one strip.
const PIECE: f32 = 48.0;
/// Where it begins: the long road's asphalt ends there.
const MOUTH: f32 = 3.6;
/// It lies so much over the long road's verge, where both are drawn, once it's that far along.
const OVER: f32 = 0.04;
const PAST: f32 = 22.0;

/// Where the miles began again that this `z` is in, as the side road comes again with them.
pub fn round(road: &Road, z: f32) -> Vec3 {
    let many = road.len() as i64;
    road.placed(road.index_of(z).div_euclid(many) * many).origin
}

/// How far the nearest road's middle is, whichever it is.
pub fn off_road(road: &Road, x: f32, z: f32) -> f32 {
    let (roads, lap) = off_each(road, x, z);
    roads.min(lap)
}

/// The same for the two roads, and for the race track.
pub fn off_each(road: &Road, x: f32, z: f32) -> (f32, f32) {
    let long = road.nearest(x, z).1.abs();
    if road.side_length().is_none() {
        return (long, f32::MAX);
    }
    let side = road.nearest_on(Way::Side, x, z).1;
    // The race track's strip is wider: as far outside of it as if it were a road's.
    let lap = road.off_strip(x, z).map_or(f32::MAX, |out| out + 16.5);
    (long.min(side.abs()), lap.max(0.0))
}

/// Those whose middle is between `z0` and `z1`, and where that is.
pub fn strips(road: &Road, lie: &mut Lie, (z0, z1): (f32, f32)) -> Vec<(Sheet, Vec3)> {
    let Some(long) = road.side_length() else {
        return vec![];
    };
    debug_assert!(z0 - z1 <= SLAB + 0.1);
    let round = round(road, (z0 + z1) * 0.5);
    let pieces = ((long - MOUTH) / PIECE).ceil();
    let each = (long - MOUTH) / pieces;
    (0..pieces as u32)
        .map(|i| MOUTH + i as f32 * each)
        .filter_map(|from| {
            let middle = road.on(Way::Side, from + each * 0.5).pos + round;
            let here = middle.z <= z0 && middle.z > z1;
            here.then(|| (strip(road, lie, round, (from, from + each)), middle))
        })
        .collect()
}

fn strip(road: &Road, lie: &mut Lie, round: Vec3, (from, to): (f32, f32)) -> Sheet {
    let rows = ((to - from) / ALONG).ceil() as usize;
    let mut strip = Sheet::default();
    for row in 0..=rows {
        let s = from + (to - from) * row as f32 / rows as f32;
        let frame = road.on(Way::Side, s);
        for lateral in ACROSS {
            let side = lateral.abs();
            // It's narrower: the shader sees the long road's width all the same.
            let out = if side < HALF_WIDTH {
                lateral * frame.half_width / HALF_WIDTH
            } else {
                lateral - (HALF_WIDTH - frame.half_width) * lateral.signum()
            };
            let mut p = round + frame.pos + frame.right * out;
            p.y = road.height(p.x, p.z) + OVER * ((PAST - s) / 4.0).clamp(0.0, 1.0);
            let wooded = if side < 4.0 {
                0.0
            } else {
                lie.wooded(p.x, p.z) * ((side - 5.0) / 6.0).clamp(0.0, 1.0)
            };
            strip.colours.push(Vec4::new(
                lie.sun(road, p.x, p.z),
                lie.woods(p.x, p.y + 0.2, p.z, 2.0),
                wooded,
                1.0,
            ));
            // Its edges go down into the grid, and at its mouth into the long road's verge.
            if side > 16.0 || (s < PAST && side > 9.0) {
                p.y -= 0.7;
            }
            strip.positions.push(p);
            strip.uvs.push(Vec2::new(lateral, s));
        }
    }
    strip.join_rows(rows);
    strip
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every metre is drawn once, and nothing where there's no such road.
    #[test]
    fn all_of_it_is_drawn_once() {
        let world = Road::world();
        let long = world.side_length().unwrap();
        // In the first round of the miles, and in the next.
        for first in [0.0, world.placed(world.len() as i64).origin.z] {
            let first = (-first / SLAB) as i32;
            let found: usize = (first + 15..first + 40)
                .map(|index| -(index as f32) * SLAB)
                .map(|z| strips(&world, &mut Lie::default(), (z, z - SLAB)).len())
                .sum();
            assert_eq!(found, ((long - MOUTH) / PIECE).ceil() as usize);
        }
        let bare = Road::default();
        let z = -25.0 * SLAB;
        assert!(strips(&bare, &mut Lie::default(), (z, z - SLAB)).is_empty());
    }
}
