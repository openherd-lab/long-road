//! The trees round the race track. It closes on itself, so they don't come and go with the slabs of the
//! long road: they come by plots, as the track itself does by pieces. Near ones become models as ever.

use super::{BUSH, FIR, Garden, Nursery, OAK, OLD_PINE, PINE, Plant, YOUNG, grow, leaves::Sheet};
use crate::{
    camera::MainCamera,
    drive::Drive,
    track::coming::{Eye, Pieces, SPENDS, WOOD},
    world::{TheRoad, TheTrack},
};
use bevy::{platform::time::Instant, prelude::*};
use road::{
    Road,
    lap::wood::{APART, Tree, dice, grows, on_side_road, spot},
};
use std::f32::consts::TAU;

/// The race track's trees are kept with the others, but by plot, and those are counted from here: they don't
/// come and go with the land.
pub const LAPS: i32 = 1_000_000;

/// How far past the lap they go.
const PAST: f32 = 260.0;
/// Trees in so large a square have their far pictures together: fewer draws, more behind you.
const PLOT: f32 = 400.0;
/// Metres of a birch's bare trunk that are below the ground.
const DEEPER: f32 = 2.4;
fn species(tree: Tree) -> usize {
    match tree {
        Tree::Pine => PINE,
        Tree::Fir => FIR,
        Tree::BareFir => FIR + 1,
        Tree::Young => YOUNG,
        Tree::Birch => OAK,
        Tree::RoundBirch => OAK + 1,
        Tree::Bush => BUSH,
        Tree::LowBush => BUSH + 1,
    }
}

/// The wood, by plots: each comes while you drive up to it, as the track itself does.
#[derive(Resource)]
pub struct Wood {
    pieces: Pieces,
    /// Where each has its middle, in the first round of the miles, and its far pictures.
    plots: Vec<(Vec2, Vec<Entity>)>,
    growing: Option<Growing>,
}

/// One plot of it, row by row.
struct Growing {
    which: usize,
    /// The rows still to do, and from where to where each goes, in the lap's own places.
    rows: std::ops::Range<i32>,
    wide: std::ops::Range<i32>,
    grown: (Vec3, Vec<Plant>, Vec<Sheet>),
}

pub fn plan(mut commands: Commands, track: Option<Res<TheTrack>>) {
    let Some(track) = track else { return };
    let Some(lap) = track.road.lap() else { return };
    let lies = |p: Vec3| (track.lies * p).xz();
    let places =
        (0..(lap.length() / 10.0) as i32).map(|i| lies(track.road.at(i as f32 * 10.0).pos));
    let (low, high) = places.fold((Vec2::MAX, Vec2::MIN), |(low, high), p| {
        (low.min(p - PAST), high.max(p + PAST))
    });
    let (low, high) = (
        (low / PLOT).floor().as_ivec2(),
        (high / PLOT).ceil().as_ivec2(),
    );
    let (mut pieces, mut plots) = (Pieces::default(), vec![]);
    for (i, j) in (low.x..high.x).flat_map(|i| (low.y..high.y).map(move |j| (i, j))) {
        let middle = (IVec2::new(i, j).as_vec2() + 0.5) * PLOT;
        pieces.add(
            middle,
            if track.is_alone() {
                f32::INFINITY
            } else {
                WOOD
            },
        );
        plots.push((middle, vec![]));
    }
    commands.insert_resource(Wood {
        pieces,
        plots,
        growing: None,
    });
}

impl Wood {
    /// The plots that are there and no further than `metres` from this place.
    pub fn near(&self, at: Vec2, metres: f32) -> impl Iterator<Item = i32> {
        let there = self.plots.iter().enumerate();
        there
            .filter(move |(_, (middle, pictures))| {
                let out = (at - *middle).abs() - PLOT * 0.5;
                !pictures.is_empty() && out.max_element() < metres
            })
            .map(|(i, _)| LAPS + i as i32)
    }
}

impl Growing {
    fn new(which: usize, middle: Vec2, track: &TheTrack) -> Self {
        // The lap lies askew, so more than the plot is looked at.
        let back = track.lies.to_matrix().inverse();
        let own = back.transform_point3(Vec3::new(middle.x, 0.0, middle.y));
        let (own, half) = (own.xz() / APART, PLOT * 0.5 * track.askew() / APART + 2.0);
        let all = |at: f32| (at - half) as i32..(at + half) as i32;
        let middle = Vec3::new(middle.x, 0.0, middle.y);
        Self {
            which,
            rows: all(own.x),
            wide: all(own.y),
            grown: (middle, vec![], vec![]),
        }
    }

    /// Plants one row, and says whether that was the last. `round` is where the miles began again.
    fn step(&mut self, world: &Road, track: &TheTrack, nursery: &Nursery, round: Vec3) -> bool {
        let Some(i) = self.rows.next() else {
            return true;
        };
        let middle = self.grown.0.xz();
        let grown = std::mem::take(&mut self.grown);
        let mut plot = grow::Plot::again(grown, nursery);
        for j in self.wide.clone() {
            let (p, by) = (spot(i, j), dice(i, j));
            let there = track.lies * Vec3::new(p.x, 0.0, p.y);
            let out = there.xz() - middle + PLOT * 0.5;
            if out.cmplt(Vec2::ZERO).any() || out.cmpge(Vec2::splat(PLOT)).any() {
                continue;
            }
            let Some((tree, scale)) = grows(&track.road, p, &by) else {
                continue;
            };
            if on_side_road(world, there) {
                continue;
            }
            let species = species(tree);
            let y = world.height(there.x, there.z);
            let tint = ((0.71 + 0.19 * by(9)) * 100.0).floor();
            // A dull day: as much light for all, and less at their feet.
            // The tall ones stand deeper, for their leaves to begin near the grass: no sky under a wood.
            let birch = (OAK..OLD_PINE).contains(&species);
            let deep = if birch { DEEPER } else { 0.2 };
            let foot = Vec3::new(there.x, y - deep, there.z);
            plot.stand(
                species,
                foot,
                (scale, by(10) * TAU),
                (tint, [1.0, 0.55, 1.0]),
            );
        }
        self.grown = plot.grown();
        let done = self.rows.is_empty();
        if done {
            self.grown.0 += round;
            for plant in &mut self.grown.1 {
                plant.at.translation += round;
            }
        }
        done
    }
}

pub fn grow_up(
    mut commands: Commands,
    (camera, drive): (Single<&Transform, With<MainCamera>>, Res<Drive>),
    (world, track): (Res<TheRoad>, Option<Res<TheTrack>>),
    nursery: Res<Nursery>,
    (wood, mut garden): (Option<ResMut<Wood>>, ResMut<Garden>),
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let (Some(mut wood), Some(track)) = (wood, track) else {
        return;
    };
    let Wood {
        pieces,
        plots,
        growing,
    } = &mut *wood;
    let begun = Instant::now();
    let eye = Eye::new(&world.0, &camera, &drive);
    let mut hurries = pieces.hurries(eye);
    for i in pieces.left(eye) {
        for picture in plots[i].1.drain(..) {
            commands.entity(picture).despawn();
        }
        garden.slabs.remove(&(LAPS + i as i32));
        growing.take_if(|one| one.which == i);
    }
    let round = world.0.began(drive.s);
    while hurries || begun.elapsed() < SPENDS {
        let Some(mut one) = growing.take() else {
            let Some(i) = pieces.next(if hurries { eye.near() } else { eye }) else {
                if std::mem::take(&mut hurries) {
                    continue;
                }
                break;
            };
            *growing = Some(Growing::new(i, plots[i].0, &track));
            continue;
        };
        if !one.step(&world.0, &track, &nursery, round) {
            *growing = Some(one);
            continue;
        }
        let (middle, plants, sheets) = one.grown;
        let sheets = [&sheets].into_iter();
        plots[one.which].1 = grow::pictures(middle, sheets, &nursery, &mut meshes, &mut commands);
        // `near::come_near` looks for them there.
        let plot = LAPS + one.which as i32;
        garden.slabs.insert(plot, (plants, vec![]));
    }
}
