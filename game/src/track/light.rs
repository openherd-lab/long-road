//! How much of the sky each corner of the track's buildings sees, worked out once, as they're put up.
//! It's true in any light: under the stand's roof it's dark at noon and at dusk.
//!
//! What stands along a track is nearly the same from metre to metre. So seen along the track, as a cut
//! through it, each row is a few boxes, and a line to the sky hits one or it doesn't.

use super::{pits, place::What, stand};
use bevy::{math::Vec2, platform::collections::HashMap, prelude::*};
use std::sync::LazyLock;

/// A box in the cut: metres away from the road, and up. Lets so much light through.
#[derive(Clone, Copy)]
struct Blocker {
    low: Vec2,
    high: Vec2,
    lets: f32,
}

const fn solid(x: (f32, f32), y: (f32, f32)) -> Blocker {
    Blocker {
        low: Vec2::new(x.0, y.0),
        high: Vec2::new(x.1, y.1),
        lets: 0.0,
    }
}

/// What a row of these is in the cut.
fn blockers(what: What) -> Vec<Blocker> {
    match what {
        What::Rail | What::Wall | What::Tyres => vec![solid((0.02, 0.2), (0.1, 1.2))],
        What::PitWall => {
            let screens = Blocker {
                lets: 0.3,
                ..solid((0.1, 0.16), (1.3, 3.8))
            };
            vec![solid((0.0, 0.35), (0.0, 1.3)), screens]
        }
        What::Garages => vec![
            solid((0.0, pits::DEEP), (0.0, pits::TALL)),
            solid((-pits::EAVES, 0.0), (pits::LIT, pits::TALL)),
            solid((-1.6, 0.0), (pits::FLOOR - 0.2, pits::FLOOR)),
            solid((-0.5, 0.0), (3.6, pits::FLOOR - 0.2)),
        ],
        What::Stand(rows) => {
            let (back, high) = stand::last(rows);
            let mut all: Vec<_> = (0..rows)
                .map(|row| {
                    let (x, y) = stand::step(row);
                    solid((x, x + stand::DEPTH), (0.0, y))
                })
                .collect();
            all.push(solid((0.0, 0.25), (0.0, stand::FRONT + 0.5)));
            all.push(solid((back - 0.3, back + 5.0), (high + 2.9, high + 3.2)));
            all.push(solid((back + 3.0, back + 6.0), (0.0, high + 7.5)));
            // The roof leans: a stair of boxes will do.
            let (low, lip) = stand::eaves(back + 5.0, high + 7.2);
            all.extend((0..8).map(|i| {
                let [a, b] = [i, i + 1].map(|i| lip.lerp(low, i as f32 / 8.0));
                solid((a.x, b.x), (b.y.min(a.y) + 0.1, a.y.max(b.y) + 0.3))
            }));
            all
        }
        _ => vec![],
    }
}

/// The ways to the sky, in the cut, and the whole of each. Always the same, and asked for by every corner.
static WAYS: LazyLock<[Vec3; 72]> = LazyLock::new(|| {
    // Each stands for as much of the sky.
    std::array::from_fn(|i| {
        let up = ((i / 12) as f32 + 0.5) / 6.0;
        let out = (1.0 - up * up).sqrt();
        let turn = ((i % 12) as f32 + 0.5) / 12.0 * std::f32::consts::TAU;
        Vec3::new(out * turn.cos(), up, out * turn.sin())
    })
});

impl Blocker {
    /// Whether a line from `at` along `way` goes through it. One that begins inside doesn't count.
    fn hides(&self, at: Vec2, way: Vec2) -> bool {
        let (a, b) = ((self.low - at) / way, (self.high - at) / way);
        let (near, far) = (a.min(b).max_element(), a.max(b).min_element());
        near > 0.0 && near < far
    }
}

/// The rows beside one place of the track, and what's known of them so far.
#[derive(Default)]
pub struct Cut {
    all: Vec<Blocker>,
    known: HashMap<[i32; 5], f32>,
}

/// What stands in a cut, how many tenths of a metre away, and whether that's towards the road.
type Standing = (What, (i32, bool));

/// Every cut there has been, by what stands in it.
#[derive(Default)]
pub struct Cuts(Vec<(Vec<Standing>, Cut)>);

impl Cuts {
    /// The one of these rows, each so many metres further from the road than what's asked about.
    pub fn of(&mut self, rows: impl Iterator<Item = (What, f32)>) -> &mut Cut {
        let rows: Vec<_> = rows.collect();
        let name = || {
            rows.iter().map(|(what, at)| {
                let tenths = (f64::from(*at) * 10.0).round_ties_even() as i32;
                (*what, (tenths, at.is_sign_negative()))
            })
        };
        // Mostly it's the one of the piece before.
        let known = self
            .0
            .iter()
            .rposition(|(cut, _)| name().eq(cut.iter().copied()));
        let i = known.unwrap_or_else(|| {
            self.0
                .push((name().collect(), Cut::new(rows.iter().copied())));
            self.0.len() - 1
        });
        &mut self.0[i].1
    }
}

impl Cut {
    /// Of `rows`, each where its front is, metres away from the road.
    pub fn new(rows: impl Iterator<Item = (What, f32)>) -> Self {
        let all = rows.flat_map(|(what, front)| {
            let at = Vec2::X * front;
            blockers(what).into_iter().map(move |blocker| Blocker {
                low: blocker.low + at,
                high: blocker.high + at,
                ..blocker
            })
        });
        Self {
            all: all.collect(),
            known: default(),
        }
    }

    /// How much of the sky that a face here looks at isn't hidden, 0 to 1.
    pub fn open(&mut self, at: Vec2, normal: Vec3) -> f32 {
        if self.all.is_empty() {
            return 1.0;
        }
        let key = [
            at.x * 20.0,
            at.y * 20.0,
            normal.x * 6.0,
            normal.y * 6.0,
            normal.z.abs() * 6.0,
        ];
        let all = &self.all;
        *self
            .known
            .entry(key.map(|n| n.round() as i32))
            .or_insert_with(|| seen(all, at + normal.truncate() * 0.04, normal))
    }
}

/// How much of the sky's light comes back up from below.
const BOUNCED: f32 = 0.6;

fn seen(all: &[Blocker], at: Vec2, normal: Vec3) -> f32 {
    let (mut light, mut most) = (0.0, 0.0);
    for way in *WAYS {
        // A little from aside too: what looks down gets the light the ground sends back.
        let weight = normal.dot(way).max(0.0) + 0.12;
        let through = all
            .iter()
            .filter(|blocker| blocker.hides(at, way.truncate()))
            .map(|blocker| blocker.lets)
            .product::<f32>();
        light += weight * through;
        most += weight;
    }
    // What looks down is lit by the ground and the seats, which see the sky themselves.
    (light / most).max(BOUNCED * -normal.y)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Dark at the back of the stand, half light in its front row, bright on top of its roof.
    #[test]
    fn a_roof_makes_it_dark() {
        const ROWS: u32 = 7;
        let (back, high) = stand::last(ROWS);
        let mut cut = Cut::new([(What::Stand(ROWS), 19.0)].into_iter());
        let mut sees = |x: f32, y: f32, normal| cut.open(Vec2::new(19.0 + x, y), normal);
        let (front, last) = (
            sees(1.0, stand::FRONT + 0.7, Vec3::Y),
            sees(back - 0.3, high + 0.1, Vec3::Y),
        );
        let (gallery, top) = (
            sees(back + 2.2, high + 3.9, -Vec3::X),
            sees(4.0, 18.0, Vec3::Y),
        );
        let under = sees(4.0, 14.0, -Vec3::Y);
        assert!(
            under > 0.3 && under < top,
            "roof from below {under}, from above {top}"
        );
        println!("front {front}, last row {last}, gallery {gallery}, roof {top}");
        assert!(top > 0.95);
        assert!(front < 0.6 && last < 0.35 && last < front);
        assert!(gallery < front);
        assert!(Cut::default().open(Vec2::ZERO, Vec3::Y) == 1.0);
    }
}
