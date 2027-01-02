//! The race track isn't all there from the start: its pieces come while you drive up to it, the nearest
//! first and a little in each frame, and go again once you've left them behind. Before the first picture,
//! and where you've jumped to, all that's in sight is made at once.

use super::{
    ground::{self, Strip},
    parked,
    place::{self, Building, Stock},
    surface::Surfaces,
};
use crate::{
    camera::MainCamera,
    car_body::Parts,
    drive::Drive,
    look::Skins,
    world::{TheRoad, TheTrack},
};
use bevy::{math::Vec3Swizzles, platform::time::Instant, prelude::*};
use road::{Road, Way};
use std::time::Duration;

/// A frame spends no more than this on it, and then finishes the small bit it's at.
pub const SPENDS: Duration = Duration::from_micros(1500);
/// Whoever gets so far in one frame has jumped.
const JUMP: f32 = 200.0;
/// Then what's no further than this is there at once, and the rest a few seconds later: all of it would
/// keep everybody waiting for the first picture.
const AT_ONCE: f32 = 800.0;
/// From the long road one sees less of it, as there's a wood between.
const FROM_LONG: f32 = 0.6;
/// On the side road there's a dense one on both sides until here, metres along. Nobody sees through it
/// what's built beside the track, but for the nearest. It's another 300 m until the stand comes in sight.
const WOOD_ENDS: f32 = 1400.0;
const THROUGH_WOOD: f32 = 500.0;
/// They stay a bit longer than they'd come, or somebody who turns round just there would wait for them
/// again and again.
const STAYS: f32 = 150.0;

/// From how far off they're there, metres from their middle.
const STRIP: f32 = 1100.0;
const LAND: f32 = 1500.0;
const BUILT: f32 = 1500.0;
const CARS: f32 = 600.0;
pub const WOOD: f32 = 1700.0;
const BALLOONS: f32 = 3500.0;

/// Which pieces of something large there are, and which of them are there now.
#[derive(Default)]
pub struct Pieces {
    all: Vec<Piece>,
    was: Option<Vec2>,
}

struct Piece {
    middle: Vec2,
    seen: f32,
    /// The wood hides it, but from near.
    low: bool,
    there: bool,
}

/// Where somebody is who looks at them.
#[derive(Clone, Copy)]
pub struct Eye {
    /// As if it were the first round of the miles.
    at: Vec2,
    /// How much of the usual distance they're seen from.
    share: f32,
    /// Whether it's between the trees of the side road.
    in_wood: bool,
    /// Nothing further off than that.
    reach: f32,
}

impl Eye {
    pub fn new(road: &Road, camera: &Transform, drive: &Drive) -> Self {
        let on_long = drive.way == Way::Long;
        Self {
            at: (camera.translation - road.began(drive.s)).xz(),
            share: if on_long { FROM_LONG } else { 1.0 },
            in_wood: drive.way == Way::Side && drive.along < WOOD_ENDS,
            reach: f32::INFINITY,
        }
    }

    /// The same, for what has to be there at once.
    pub fn near(self) -> Self {
        Self {
            reach: AT_ONCE,
            ..self
        }
    }
}

impl Piece {
    /// From how far off it's there for this one.
    fn seen_by(&self, eye: Eye) -> f32 {
        let wood = if self.low && eye.in_wood {
            THROUGH_WOOD
        } else {
            f32::INFINITY
        };
        (self.seen * eye.share).min(wood)
    }
}

impl Pieces {
    /// Its number is how many were there before.
    pub fn add(&mut self, middle: Vec2, seen: f32) {
        self.all.push(Piece {
            middle,
            seen,
            low: false,
            there: false,
        });
    }

    /// The same, for what a wood hides.
    pub fn add_low(&mut self, middle: Vec2, seen: f32) {
        self.add(middle, seen);
        self.all.last_mut().unwrap().low = true;
    }

    /// The nearest that's missing. It's there from now on.
    pub fn next(&mut self, eye: Eye) -> Option<usize> {
        let missing = self.all.iter().enumerate().filter(|(_, one)| !one.there);
        let near = missing
            .map(|(i, one)| (i, one.middle.distance(eye.at), one.seen_by(eye)))
            .filter(|(_, far, seen)| *far < seen.min(eye.reach));
        let (i, ..) = near.min_by(|a, b| a.1.total_cmp(&b.1))?;
        self.all[i].there = true;
        Some(i)
    }

    /// Those one has left behind. They aren't there from now on.
    pub fn left(&mut self, eye: Eye) -> Vec<usize> {
        let mut left = vec![];
        for (i, one) in self.all.iter_mut().enumerate() {
            if one.there && one.middle.distance(eye.at) > one.seen_by(eye) + STAYS {
                one.there = false;
                left.push(i);
            }
        }
        left
    }

    /// Whether all in sight is missing, so that it has to come at once.
    pub fn hurries(&mut self, eye: Eye) -> bool {
        let was = self.was.replace(eye.at);
        was.is_none_or(|was| was.distance(eye.at) > JUMP)
    }
}

enum Part {
    /// So many metres from the start line.
    Strip(f32),
    Land(IVec2),
    Built(place::Which),
    Cars,
}

/// What takes longer than a frame may, in small bits.
enum Work {
    Strip(Strip),
    Built(Building),
}

#[derive(Resource)]
pub struct Coming {
    pieces: Pieces,
    /// What each is, and what there is of it.
    parts: Vec<(Part, Vec<Entity>)>,
    stock: Stock,
    /// What's being put together.
    work: Option<(usize, Work)>,
    cars: parked::Look,
}

impl Coming {
    /// Whether all of the stand and the garages is up.
    pub fn has_straight(&self) -> bool {
        let stretches = (place::STAND.from / place::STRETCH).floor() as i32
            ..(place::STAND.to / place::STRETCH).ceil() as i32;
        let up = self.parts.iter().filter(|(part, there)| {
            matches!(part, Part::Built(place::Which::Solid(i)) if stretches.contains(i))
                && !there.is_empty()
        });
        up.count() == stretches.len()
    }
}

pub fn plan(
    mut commands: Commands,
    track: Res<TheTrack>,
    mut plain: ResMut<Assets<StandardMaterial>>,
) {
    let road = &track.road;
    let Some(lap) = road.lap() else { return };
    let (mut pieces, mut parts) = (Pieces::default(), vec![]);
    let mut add = |part: Part, middle: Vec3, seen: f32| {
        // By itself it's all there all the time.
        let seen = if track.is_alone() {
            f32::INFINITY
        } else {
            seen
        };
        let middle = (track.lies * middle).xz();
        match &part {
            Part::Built(which) if *which != place::Which::Balloons => pieces.add_low(middle, seen),
            _ => pieces.add(middle, seen),
        }
        parts.push((part, vec![]));
    };
    for from in ground::strips(lap) {
        add(Part::Strip(from), road.at(from + 50.0).pos, STRIP);
    }
    for (at, middle) in ground::lands(&track, lap) {
        add(Part::Land(at), middle, LAND);
    }
    for (which, middle) in place::all(road) {
        let seen = match which {
            place::Which::Balloons => BALLOONS,
            _ => BUILT,
        };
        add(Part::Built(which), middle, seen);
    }
    add(Part::Cars, parked::middle(road), CARS);
    commands.insert_resource(Coming {
        pieces,
        parts,
        stock: Stock::new(road),
        work: None,
        cars: parked::Look::new(&mut plain),
    });
}

pub fn come(
    mut commands: Commands,
    (camera, drive): (Single<&Transform, With<MainCamera>>, Res<Drive>),
    (world, track): (Res<TheRoad>, Res<TheTrack>),
    (skins, surfaces, cars): (Res<Skins>, Res<Surfaces>, Res<Parts>),
    coming: Option<ResMut<Coming>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let Some(mut coming) = coming else { return };
    let Coming {
        pieces,
        parts,
        stock,
        work,
        cars: look,
    } = &mut *coming;
    let begun = Instant::now();
    let eye = Eye::new(&world.0, &camera, &drive);
    let mut hurries = pieces.hurries(eye);
    for i in pieces.left(eye) {
        for entity in parts[i].1.drain(..) {
            commands.entity(entity).despawn();
        }
        work.take_if(|(at, _)| *at == i);
    }
    let lies = Transform::from_translation(world.0.began(drive.s)) * track.lies;
    while hurries || begun.elapsed() < SPENDS {
        let Some((i, mut bits)) = work.take() else {
            let Some(i) = pieces.next(if hurries { eye.near() } else { eye }) else {
                if std::mem::take(&mut hurries) {
                    continue;
                }
                break;
            };
            let there = &mut parts[i];
            match &there.0 {
                Part::Strip(from) => {
                    *work = Some((i, Work::Strip(Strip::new(&track.road, *from))));
                }
                Part::Land(at) => {
                    let land =
                        ground::land(&mut commands, &mut meshes, &skins, (&world.0, &track), *at);
                    commands.entity(land).insert(lies * ground::corner(*at));
                    there.1 = vec![land];
                }
                Part::Cars => {
                    there.1 =
                        parked::park(&mut commands, &track.road, &cars, look, lies, &mut meshes)
                }
                Part::Built(which) => {
                    *work = Some((i, Work::Built(Building::new(stock, &track.road, *which))))
                }
            }
            continue;
        };
        let whole = match &mut bits {
            Work::Strip(strip) => strip.step(&track.road),
            Work::Built(building) => building.step(stock, &track.road),
        };
        if !whole {
            *work = Some((i, bits));
            continue;
        }
        parts[i].1 = match bits {
            Work::Strip(strip) => strip.spawn(&mut commands, &mut meshes, &skins, lies),
            Work::Built(built) => place::spawn(&mut commands, &mut meshes, &surfaces, built, lies),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_come_nearest_first_and_go_behind_you() {
        let mut pieces = Pieces::default();
        for i in 0..20 {
            pieces.add(Vec2::new(i as f32 * 100.0, 0.0), 500.0);
        }
        let eye = |x: f32, share: f32| Eye {
            at: Vec2::new(x, 0.0),
            share,
            in_wood: false,
            reach: f32::INFINITY,
        };
        let here = eye(210.0, 1.0);
        assert!(pieces.hurries(here) && !pieces.hurries(eye(240.0, 1.0)));
        let came: Vec<usize> = std::iter::from_fn(|| pieces.next(here)).collect();
        assert_eq!(came, [2, 3, 1, 4, 0, 5, 6, 7]);
        assert!(pieces.left(eye(600.0, 1.0)).is_empty());
        let at_once = Eye {
            reach: 150.0,
            ..eye(900.0, 1.0)
        };
        assert_eq!(pieces.next(at_once), Some(9));
        assert_eq!(pieces.left(eye(900.0, 1.0)), [0, 1, 2]);
        assert_eq!(pieces.next(eye(200.0, 0.1)), Some(2));
        assert_eq!(pieces.next(eye(200.0, 0.1)), None);
        assert!(pieces.hurries(eye(1900.0, 1.0)));
    }
    #[test]
    fn a_wood_hides_what_is_low() {
        let mut pieces = Pieces::default();
        pieces.add_low(Vec2::X * 400.0, 1500.0);
        pieces.add_low(Vec2::X * 600.0, 1500.0);
        pieces.add(Vec2::X * 1000.0, 1500.0);
        let eye = |in_wood| Eye {
            at: Vec2::ZERO,
            share: 1.0,
            in_wood,
            reach: f32::INFINITY,
        };
        let mut came =
            |in_wood| std::iter::from_fn(|| pieces.next(eye(in_wood))).collect::<Vec<_>>();
        assert_eq!(came(true), [0, 2]);
        assert_eq!(came(false), [1]);
        // Turning round, those nearby stay a bit longer.
        assert!(pieces.left(eye(true)).is_empty());
        pieces.all[1].middle *= 1.2;
        assert_eq!(pieces.left(eye(true)), [1]);
    }
}
