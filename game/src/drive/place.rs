//! Which of the roads the car is on, and where.

use super::Drive;
use crate::world::TheRoad;
use car::{Input as CarInput, Make};
use road::{Frame, Way};
use robot::Style;

/// So far past the edge of another road's asphalt counts as being on it.
const ON: f32 = 1.0;
/// So far from the long road's middle none of those on it can be seen or heard.
const GONE: f32 = 450.0;
/// Over these metres of the side road the weather turns into the race track's.
const TURNS: (f32, f32) = (300.0, 1500.0);

/// Where the side road has left the long one's asphalt: whoever begins nearer is on that one.
const PAST_FORK: f32 = 15.0;

/// Where the game begins, on which road, `asked` metres along it. If nobody says: just before the sign,
/// and on a track before the start line.
pub(super) fn first(road: &TheRoad, asked: Option<f32>) -> (Way, f32) {
    let way = match road.0.lap_lies() {
        Some(_) => crate::track::starts_on(),
        None => Way::Long,
    };
    let usual = match road.0.lap_length() {
        Some(length) if crate::track::asked() => length - 8.8,
        _ => 6.0,
    };
    let at = asked.unwrap_or(usual);
    match way {
        Way::Side => (way, at.max(PAST_FORK)),
        _ => (way, at),
    }
}

impl Drive {
    /// A whole car on another road, or elsewhere on this one, with you in it. Of the miles it's the
    /// same round as now.
    pub fn jump_to(&mut self, way: Way, along: f32, road: &TheRoad) {
        let round = road.0.began(self.s).z;
        let along = match way {
            Way::Long => {
                let once = road.0.len() as f32 * road::MILE;
                (self.s / once).floor() * once + along
            }
            Way::Side => along.max(PAST_FORK),
            Way::Lap => along,
        };
        let z = match way {
            Way::Long => 0.0,
            _ => road.0.on(way, along).pos.z + round,
        };
        *self = Self {
            life: self.life + 1,
            alone: self.alone,
            ..Self::at(road, way, along, z)
        };
    }

    /// Keeps to the road it's on, even far out in the woods, until it's on another one's asphalt.
    pub fn locate(&mut self, road: &TheRoad) {
        let (x, z) = (self.car.pos.x, self.car.pos.z);
        let here = road.0.way_at(x, z);
        if here != self.way {
            let (s, lateral) = road.0.nearest_on(here, x, z);
            if lateral.abs() < road.0.on(here, s).half_width + ON {
                self.way = here;
            }
        }
        self.along = road.0.nearest_on(self.way, x, z).0;
        self.s = on_the_long_road(road, self.way, self.along, z);
    }

    /// The road it's on, so many metres on from here.
    pub fn ahead(&self, road: &TheRoad, metres: f32) -> Frame {
        road.0
            .on_near(self.way, self.along + metres, self.car.pos.z)
    }

    /// Whether it's so far from the long road that the others there may wait until it's back. Nor does
    /// what stands beside that road have to be there at once.
    pub fn is_gone(&self, road: &TheRoad) -> bool {
        let (x, z) = (self.car.pos.x, self.car.pos.z);
        self.way != Way::Long && road.0.nearest(x, z).1.abs() > GONE
    }

    /// How much of the race track's grey day is here, 0 to 1.
    pub fn grey(&self) -> f32 {
        match self.way {
            // The track by itself is one road, and goes by that name.
            Way::Long if self.alone => 1.0,
            Way::Long => 0.0,
            Way::Side => {
                let t = ((self.along - TURNS.0) / (TURNS.1 - TURNS.0)).clamp(0.0, 1.0);
                t * t * (3.0 - 2.0 * t)
            }
            Way::Lap => 1.0,
        }
    }

    /// The robot on the side road or the race track.
    pub(super) fn follow(&self, road: &TheRoad, make: &'static Make) -> CarInput {
        let lane = match self.way {
            Way::Lap => 0.0,
            _ => self.ahead(road, 0.0).half_width * 0.5,
        };
        let style = Style {
            make,
            way: self.way,
            lane,
            top: 24.0,
            ..Style::default()
        };
        robot::keys(&self.car, &road.0, &style)
    }
}

/// How far along the long road that is: away from it, where one left it.
pub(super) fn on_the_long_road(road: &TheRoad, way: Way, along: f32, z: f32) -> f32 {
    match way {
        Way::Long => along,
        _ => road.0.leaves_at(z).unwrap_or(along),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ::traffic::Traffic;
    use car::STEP;
    use road::Road;

    /// By itself from `along` for so many seconds.
    fn driven(road: &TheRoad, way: Way, along: f32, seconds: f32) -> Drive {
        let mut drive = Drive::at(road, way, along, 0.0);
        let mut others = Traffic::new(&road.0, drive.s, 900.0, 11);
        drive.driver.autopilot = true;
        for _ in 0..(seconds / STEP) as u32 {
            drive.decide(&others, road);
            drive.step(&mut others, road);
        }
        drive
    }

    #[test]
    fn it_knows_the_road_it_is_on() {
        let road = TheRoad(Road::world());
        let fork = road.0.leaves_at(0.0).expect("a side road");

        let up = driven(&road, Way::Side, 900.0, 8.0);
        assert!(up.way == Way::Side && up.along > 960.0, "{}", up.along);
        assert_eq!(up.s, fork);
        assert!((0.1..0.9).contains(&up.grey()));

        let lap = driven(&road, Way::Lap, 20.0, 8.0);
        assert!(lap.way == Way::Lap && lap.along > 80.0, "{}", lap.along);
        assert_eq!((lap.s, lap.grey()), (fork, 1.0));

        let past = driven(&road, Way::Long, fork - 60.0, 8.0);
        assert!(past.way == Way::Long && past.s > fork, "{}", past.s);
        assert_eq!(past.grey(), 0.0);

        let alone = Drive {
            alone: true,
            ..past
        };
        assert_eq!(alone.grey(), 1.0);
    }

    /// `?place=side&auto`, for measuring: by itself from the long road to the gate.
    #[test]
    fn it_finds_its_way_up_the_side_road() {
        let road = TheRoad(Road::world());
        let long = road.0.side_length().expect("a side road");
        let up = driven(&road, Way::Side, PAST_FORK, long / 24.0);
        assert!(
            up.way == Way::Side && up.along > long - 200.0,
            "{}",
            up.along
        );
    }

    /// Nobody drives on where you can't meet them, and when you're back they do.
    #[test]
    fn the_others_wait_while_you_are_on_the_race_track() {
        let road = TheRoad(Road::world());
        let moved = |way: Way, along: f32| {
            let mut drive = Drive::at(&road, way, along, 0.0);
            let mut others = Traffic::new(&road.0, drive.s, 200.0, 11);
            let before: Vec<f32> = others.others.iter().map(|other| other.s).collect();
            for _ in 0..240 {
                drive.step(&mut others, &road);
            }
            let after = others.others.iter().map(|other| other.s);
            before.iter().zip(after).filter(|(a, b)| **a != *b).count()
        };
        assert_eq!(moved(Way::Lap, 20.0), 0);
        assert_eq!(moved(Way::Side, 1500.0), 0);
        assert!(moved(Way::Side, 100.0) > 3 && moved(Way::Long, 2800.0) > 3);
    }

    /// From anywhere to anywhere, in the second round of the miles too.
    #[test]
    fn it_jumps_to_any_road() {
        let road = TheRoad(Road::world());
        let once = road.0.len() as f32 * road::MILE;
        for round in [0.0, once] {
            let mut drive = Drive::at(&road, Way::Long, round + 400.0, 0.0);
            let places = [
                (Way::Lap, 20.0),
                (Way::Side, 900.0),
                (Way::Long, 5000.0),
                (Way::Lap, 2300.0),
                (Way::Long, 60.0),
            ];
            for (i, (way, along)) in places.into_iter().enumerate() {
                drive.jump_to(way, along, &road);
                let meant = if way == Way::Long {
                    round + along
                } else {
                    along
                };
                drive.locate(&road);
                assert!(drive.way == way, "{i} of round {round}");
                assert!((drive.along - meant).abs() < 1.0, "{} {meant}", drive.along);
                assert_eq!(drive.life, i as u32 + 1);
                let began = road.0.began(round + 1.0).z;
                let off = drive.car.pos.z - began - road.0.on(way, along).pos.z;
                assert!(off.abs() < 10.0, "{off} m from where it should be");
            }
        }
    }

    #[test]
    fn it_changes_roads_on_their_asphalt_only() {
        let road = TheRoad(Road::world());
        // In the second round of the miles too.
        let round = road.0.began(road.0.len() as f32 * road::MILE);
        let z = road.0.on(Way::Side, 900.0).pos.z + round.z;
        let again = Drive::at(&road, Way::Side, 900.0, z);
        let mut same = again.clone();
        same.locate(&road);
        assert!(same.way == Way::Side && (same.along - 900.0).abs() < 0.5);
        assert_eq!((same.s, again.s), (again.s, road.0.leaves_at(z).unwrap()));

        let mut drive = Drive::at(&road, Way::Long, 2800.0, 0.0);
        let mut go = |way: Way, s: f32, right: f32| {
            let f = road.0.on(way, s);
            drive.car.pos = f.pos + f.right * right;
            drive.locate(&road);
            drive.way
        };
        assert!(go(Way::Side, 300.0, 1.0) == Way::Side);
        assert!(go(Way::Side, 320.0, 60.0) == Way::Side, "out in the woods");
        assert!(go(Way::Lap, 2600.0, 0.0) == Way::Lap);
        assert!(go(Way::Long, 400.0, -1.5) == Way::Long);
    }
}
