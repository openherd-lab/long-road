//! Where the trees round the race track stand, and what they are. The game plants them, and the map in
//! the menu shows them.

use super::{Bank, CREST};
use crate::{Road, Way, noise::unit, side::wooded};
use glam::{FloatExt, Vec2, Vec3};

/// From one tree to the next, before each goes a little astray.
pub const APART: f32 = 6.8;
/// Metres past the asphalt where the first may stand, and behind the rail, which swings out behind a
/// bed of gravel by no more than so much.
const CLEAR: f32 = 26.0;
const BEHIND: f32 = 11.5;
const FURTHEST: f32 = 15.0;
/// So many metres of it are its first rows.
const FIRST: f32 = 16.0;
/// How deep the wood is where it stands beside the track; and past what nobody sees any more of it.
const DEEP: f32 = 45.0;
const HIDDEN: f32 = 120.0;
/// How thick a wood is where its tall trees begin: 0.06 is its very edge.
const RAGGED: f32 = 0.2;
/// None of them this near to the middle of the side road. Behind the track's dense front the side road
/// has its own wood, and they leave room for it.
const ASIDE: f32 = 9.0;
/// How far from the middle of the straight the yard behind the stand goes.
const YARD: f32 = 86.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tree {
    Pine,
    Fir,
    /// Another fir.
    BareFir,
    Young,
    Birch,
    /// Another birch.
    RoundBirch,
    Bush,
    LowBush,
}

fn bush(by: f32) -> Tree {
    if by < 0.4 { Tree::LowBush } else { Tree::Bush }
}

/// Everything that's left to chance about one tree, the same each time.
pub fn dice(i: i32, j: i32) -> impl Fn(u32) -> f32 {
    move |salt| unit((i * 7919 + j) as u32, salt + 500)
}

/// Where one may stand, in the lap's own places.
pub fn spot(i: i32, j: i32) -> Vec2 {
    let by = dice(i, j);
    (Vec2::new(i as f32, j as f32) + Vec2::new(by(20), by(21)) * 0.8) * APART
}

/// Where nothing grows: the stand and the pits, from and to along the lap, and how far to each side.
fn built_up(s: f32, length: f32, lateral: f32) -> bool {
    let s = if s > length * 0.5 { s - length } else { s };
    // One drives in there.
    if s.abs() < 18.0 && (-170.0..0.0).contains(&lateral) {
        return true;
    }
    // Where the straight ends on its left there's a stand across it.
    let to = if lateral < 0.0 { 425.0 } else { 400.0 };
    let deep = match lateral {
        left if left < 0.0 => YARD,
        // Past the garages the wood comes up to the paddock.
        _ if s > 182.0 => 44.0,
        _ => 62.0,
    };
    (-470.0..to).contains(&s) && lateral.abs() < deep
}

/// What one drives towards on the side road: the wood behind the stand's yard. Not the planted one of a
/// single kind, but pines, firs and a few birches of every age in groups, and the stand between them.
fn before_the_yard(p: Vec2, by: impl Fn(u32) -> f32) -> Option<(Tree, f32)> {
    let group = patches(p + 300.0, 34.0) * 0.65 + patches(p + 1300.0, 15.0) * 0.35;
    if by(1) > ((group - 0.36) * 3.2).clamp(0.0, 0.85) {
        return None;
    }
    // The middle of a group has the tall ones, its edge what came up since.
    let inner = ((group - 0.36) * 3.0).clamp(0.0, 1.0);
    if by(2) > 0.3 + 0.55 * inner {
        return Some(match by(3) {
            x if x < 0.55 => (bush(by(4)), 0.9 + 0.9 * by(5)),
            _ => (Tree::Young, 0.5 + 1.0 * by(5)),
        });
    }
    let species = match by(6) {
        x if x < 0.56 => Tree::Pine,
        x if x < 0.80 => Tree::Fir,
        _ => Tree::Birch,
    };
    Some((species, 0.72 + 0.25 * inner + 0.38 * by(8)))
}

/// Soft patches some `wide` metres across, 0 to 1.
fn patches(p: Vec2, wide: f32) -> f32 {
    let q = p / wide;
    let (cell, f) = (q.floor(), q.fract_gl());
    let f = f * f * (3.0 - 2.0 * f);
    let at = |x: i32, y: i32| {
        let c = cell.as_ivec2() + glam::IVec2::new(x, y);
        unit(c.x as u32, c.y as u32 ^ 0x5A5A)
    };
    let (near, far) = (at(0, 0).lerp(at(1, 0), f.x), at(0, 1).lerp(at(1, 1), f.x));
    near.lerp(far, f.y)
}

/// What grows there, if anything: its species, and how large it is.
pub fn grows(road: &Road, p: Vec2, by: impl Fn(u32) -> f32) -> Option<(Tree, f32)> {
    let lap = road.lap()?;
    let (s, lateral) = road.nearest(p.x, p.y);
    if built_up(s, lap.length(), lateral) {
        return None;
    }
    // A bank to sit on has a stand on top, and nothing in its way.
    let bare = Bank::at(s, lateral.signum()).is_some_and(|bank| !bank.wooded);
    if bare && lateral.abs() < CREST + 32.0 {
        return None;
    }
    let out = lateral.abs() - road.at(s).half_width - CLEAR;
    if !(0.0..HIDDEN + FURTHEST).contains(&out) {
        return None;
    }
    let rail = lap.barrier(s, lateral.signum()).map_or(0.0, f32::abs);
    let out = out.min(lateral.abs() - rail - BEHIND);
    if !(0.0..HIDDEN).contains(&out) {
        return None;
    }
    let along = if s > lap.length() * 0.5 {
        s - lap.length()
    } else {
        s
    };
    if lateral < -YARD && (-470.0..425.0).contains(&along) {
        return before_the_yard(p, by);
    }
    let wood = patches(p, 130.0) * 0.7 + patches(p + 900.0, 47.0) * 0.3;
    // Dense where it faces the track; thinner behind, where nobody sees between the trunks.
    let dense = if out < DEEP { 0.9 } else { 0.35 };
    if wood < 0.06 || by(1) > dense || (wood < RAGGED && out > DEEP) {
        return None;
    }
    // Bushes and young firs at the edge and a few rows in: no light falls through under the crowns.
    // And where a wood thins out only those: a tall tree by itself is a crown in the air from afar, as
    // its trunk is too thin to be seen.
    let under = match out {
        _ if wood < RAGGED => 1.0,
        out if out < 10.0 => 0.45,
        _ => 0.3,
    };
    if out < DEEP && by(2) < under {
        return Some(if by(3) < 0.75 {
            (bush(by(4)), 1.2 + 0.8 * by(5))
        } else {
            (Tree::Young, 0.6 + 0.7 * by(5))
        });
    }
    Some(grown_up(p, out, by))
}

/// One of the wood's tall trees, `out` metres from where it begins.
fn grown_up(p: Vec2, out: f32, by: impl Fn(u32) -> f32) -> (Tree, f32) {
    // One kind, as a planted wood has it: a dark wall. Birches of two shapes, and a few firs, in patches.
    // A fir has more boughs to draw than a birch, so in the first rows there are fewer: their tips show above
    // the birches from behind, too.
    let firs = (patches(p + 400.0, 90.0) - 0.5) * if out < FIRST { 0.35 } else { 1.5 };
    let species = match by(6) {
        x if x < firs => {
            if by(7) < 0.7 {
                Tree::BareFir
            } else {
                Tree::Fir
            }
        }
        _ if by(7) < 0.5 => Tree::RoundBirch,
        _ => Tree::Birch,
    };
    // Behind they're thin and lower: one that looked over the others would hang in the sky, its trunk too
    // thin to be seen from afar.
    // In front they go up and down by groups, as the ground is better here and worse there: all of one
    // height, their tops are a row of lumps. And each by itself, or a row of them is a hedge.
    let tall = if out < DEEP {
        0.84 + 0.34 * patches(p + 2100.0, 38.0) + 0.30 * by(11)
    } else {
        0.92
    };
    (species, tall + 0.15 * by(8))
}

/// Whether the side road, or its own wood, is where a tree of the lap's would stand in the world.
pub fn on_side_road(world: &Road, there: Vec3) -> bool {
    world.side_length().is_some()
        && (world.nearest_on(Way::Side, there.x, there.z).1.abs() < ASIDE
            || wooded(world, there.x, there.z))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A few thousand, and none of them where a car gets to.
    #[test]
    fn trees_stand_clear_of_the_track() {
        let road = Road::track();
        let mut many = 0;
        for i in -240..240 {
            for j in -240..240 {
                let p = Vec2::new(i as f32, j as f32) * APART;
                if grows(&road, p, dice(i, j)).is_some() {
                    let (s, lateral) = road.nearest(p.x, p.y);
                    assert!(lateral.abs() > road.at(s).half_width + 20.0);
                    let rail = road.lap().unwrap().barrier(s, lateral.signum());
                    assert!(rail.is_none_or(|rail| lateral.abs() > rail.abs() + 11.0));
                    many += 1;
                }
            }
        }
        println!("{many} trees");
        assert!((1500..12000).contains(&many), "{many}");
    }
}
