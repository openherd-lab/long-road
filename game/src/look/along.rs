//! The roads by which small things grow, in stretches of a few metres: the long road, and the side road,
//! if this world has one.

use super::slab::side;
use bevy::prelude::*;
use road::{Ground, Road, Way};

/// Metres of road in a stretch.
pub const STRETCH: f32 = 8.0;
/// The side road's stretches are counted from here.
const SIDE: i32 = 1_000_000;
/// Where they begin on it, past the long road's own verge, and how long before its end they stop.
const MOUTH: f32 = 30.0;
const GATE: f32 = 12.0;
/// Nobody further from the side road than this sees what grows by it.
const AWAY: f32 = 130.0;

/// From here on nothing small by the long road is seen: from the side road its own wood is in between, and
/// the race track lies further off.
const LEFT: f32 = 150.0;
/// Nobody gets so many metres further in one frame but by a jump.
const JUMPS: f32 = 40.0;

/// Where the eye is, along each road.
pub struct Eye {
    long: f32,
    side: Option<f32>,
    /// Far from the long road.
    left: bool,
}

impl Eye {
    pub fn new(road: &Road, eye: Vec3) -> Self {
        let side = road.side_length().and_then(|_| {
            let from = side::round(road, eye.z);
            let (s, lateral) = road.nearest_on(Way::Side, eye.x - from.x, eye.z - from.z);
            (lateral.abs() < AWAY).then_some(s)
        });
        let (long, lateral) = road.nearest(eye.x, eye.z);
        Self {
            long,
            side,
            left: lateral.abs() > LEFT,
        }
    }

    /// Whether it's near neither road: then nothing small grows there.
    fn is_away(&self) -> bool {
        self.left && self.side.is_none()
    }

    /// The same in longer stretches, each so many metres: `ahead` and `behind` are in stretches too.
    /// One comes along the long road from one end, and along the side road from both.
    pub fn stretches(
        &self,
        road: &Road,
        long: f32,
        (behind, ahead): (i32, i32),
    ) -> impl Iterator<Item = i32> + use<> {
        let cell = move |s: f32| (s / long).floor() as i32;
        let here = cell(self.long);
        let own = (!self.left).then_some(here - behind..=here + ahead);
        let side = self.side.zip(road.side_length()).map(|(here, end)| {
            let (from, to) = (cell(MOUTH) + 1, cell(end - GATE) - 1);
            (cell(here) - ahead).max(from)..=(cell(here) + ahead).min(to)
        });
        let side = side.into_iter().flatten().map(|i| i + SIDE);
        own.into_iter().flatten().chain(side)
    }

    /// How far along its road a stretch's middle is from the eye.
    pub fn off(&self, stretch: i32) -> f32 {
        let (here, stretch) = if on_side(stretch) {
            (self.side, stretch - SIDE)
        } else {
            (Some(self.long), stretch)
        };
        let middle = (stretch as f32 + 0.5) * STRETCH;
        here.map_or(f32::MAX, |here| (middle - here).abs())
    }

    /// The stretches less than `far` from it that have something.
    pub fn around(&self, road: &Road, far: f32) -> impl Iterator<Item = i32> + use<> {
        let cells = |here: f32, from: f32, to: f32| {
            let cell = |s: f32| (s / STRETCH).floor() as i32;
            cell((here - far).max(from))..=cell((here + far).min(to))
        };
        let side = self.side.zip(road.side_length());
        let side = side.map(|(here, long)| cells(here, MOUTH, long - GATE));
        let own = (!self.left).then(|| cells(self.long, 0.0, f32::MAX));
        own.into_iter()
            .flatten()
            .chain(side.into_iter().flatten().map(|i| i + SIDE))
    }
}

pub fn on_side(stretch: i32) -> bool {
    stretch >= SIDE / 2
}

/// How the eye came where it is.
#[derive(Default)]
pub struct Came {
    from: Option<Vec3>,
    was_away: bool,
}

impl Came {
    /// Whether what grows there has to be there at once: at the start and after a jump. Who comes driving
    /// from where nothing grew, such as the race track, gets it bit by bit, or that frame would be late.
    pub fn at_once(&mut self, eye: Vec3, here: &Eye) -> bool {
        let jumped = self
            .from
            .replace(eye)
            .is_none_or(|from| from.distance(eye) > JUMPS);
        let was_away = std::mem::replace(&mut self.was_away, here.is_away());
        jumped || !was_away
    }
}

/// A line across the road a stretch belongs to: its middle, and which way is right, level.
pub struct Across {
    pub middle: Vec3,
    pub right: Vec3,
    /// How much less wide than the long road on each side.
    narrower: f32,
}

impl Across {
    /// So much of the stretch along, and a stretch is `long` metres. `near` is a z anywhere in the same
    /// round of the miles.
    pub fn new(road: &Road, stretch: i32, (along, long): (f32, f32), near: f32) -> Self {
        let (way, stretch, from) = if on_side(stretch) {
            (Way::Side, stretch - SIDE, side::round(road, near))
        } else {
            (Way::Long, stretch, Vec3::ZERO)
        };
        let frame = road.on(way, (stretch as f32 + along) * long);
        let narrower = match way {
            Way::Side => road::HALF_WIDTH - frame.half_width,
            _ => 0.0,
        };
        Self {
            middle: from + frame.pos,
            right: frame.right.with_y(0.0).normalize(),
            narrower,
        }
    }

    /// Metres to the right of the middle of a road as wide as the long one, at the middle's height.
    pub fn out(&self, out: f32) -> Vec3 {
        self.middle + self.right * (out - self.narrower * out.signum())
    }
}

/// A place by the road a stretch belongs to, on the ground.
pub fn beside(road: &Road, stretch: i32, along: f32, out: f32, near: f32) -> Vec3 {
    let p = Across::new(road, stretch, (along, STRETCH), near).out(out);
    p.with_y(road.ground(p.x, p.z).height)
}

/// So much higher than a lake, and no steeper than so, something can grow or lie.
const DRY: f32 = 0.35;
const STEEP: f32 = 0.72;

/// Whether anything has a hold there: not in a lake, and not on a rock face.
pub fn holds(road: &Road, p: Vec3, ground: &Ground) -> bool {
    let water = road.placed(road.index_of(p.z)).water();
    ground.normal.y > STEEP && water.is_none_or(|water| ground.height > water + DRY)
}

/// Whether the grass is kept short there.
pub fn mown(road: &Road, stretch: i32, long: f32) -> bool {
    !on_side(stretch) && road.mown((stretch as f32 + 0.5) * long)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// By the lake and in the mountains too, but neither in the water nor on a cliff.
    #[test]
    fn it_holds_along_every_mile() {
        let road = Road::default();
        for mile in 0..road.len() {
            let mut held = 0;
            for i in 0..80 {
                let s = (mile as f32 + i as f32 / 80.0) * road::MILE;
                for out in [-14.0, -8.0, 8.0, 14.0] {
                    let p = road.beside(s, out);
                    let ground = road.ground(p.x, p.z);
                    let water = road.placed(road.index_of(p.z)).water();
                    let wet = water.is_some_and(|water| ground.height < water);
                    let holds = holds(&road, p, &ground);
                    assert!(!(wet && holds), "in the water at {s}, {out}");
                    held += usize::from(holds);
                }
            }
            println!("mile {mile}: at {held} of 320 places");
            assert!(held > 160, "only at {held} places of mile {mile}");
        }
    }

    #[test]
    fn nothing_small_grows_for_the_race_track_and_who_leaves_it_gets_it_bit_by_bit() {
        let world = Road::world();
        let track = world.on(Way::Lap, 720.0).pos;
        let eye = Eye::new(&world, track);
        assert!(eye.is_away());
        assert_eq!(eye.stretches(&world, 16.0, (3, 8)).count(), 0);
        assert_eq!(eye.around(&world, 60.0).count(), 0);

        let by_road = world.at(100.0).pos;
        let (near, step) = (Eye::new(&world, by_road), Vec3::X);
        let mut came = Came::default();
        assert!(came.at_once(by_road, &near), "the start");
        assert!(came.at_once(by_road + step, &near), "another setting");
        assert!(came.at_once(track, &eye), "a jump");
        assert!(!came.at_once(track + step, &near), "driving up");
        came.at_once(track, &eye);
        assert!(came.at_once(by_road, &near), "a jump back");
    }

    #[test]
    fn each_road_has_its_own_stretches() {
        let world = Road::world();
        let at = world.on(Way::Side, 700.0).pos;
        let eye = Eye::new(&world, at);
        let all: Vec<i32> = eye.around(&world, 60.0).collect();
        assert!((14..18).contains(&all.len()), "{}", all.len());
        for &stretch in &all {
            assert!(on_side(stretch) && eye.off(stretch) < 70.0);
            let p = beside(&world, stretch, 0.5, 10.0, at.z);
            let lateral = world.nearest_on(Way::Side, p.x, p.z).1;
            assert!((lateral - 9.5).abs() < 0.3, "{lateral}");
        }
        // Nothing by the long road from up here, and on both sides of it at the fork.
        let of = |s: f32| {
            let eye = Eye::new(&world, world.on(Way::Side, s).pos);
            let all: Vec<i32> = eye.stretches(&world, 16.0, (2, 7)).collect();
            (all.iter().filter(|i| on_side(**i)).count(), all.len())
        };
        assert_eq!(of(700.0), (15, 15));
        let (side, all) = of(20.0);
        assert!(side > 5 && all == side + 10, "{side} of {all}");
        // Where the trip begins there's only the long road, and without the side road always.
        for road in [&world, &Road::default()] {
            let eye = Eye::new(road, road.at(100.0).pos);
            assert!(eye.around(road, 60.0).all(|i| !on_side(i)));
            assert_eq!(eye.around(road, 60.0).count(), 16);
        }
    }
}
