//! Your crash once more, in slow motion and from the roadside: V, for a few seconds after it.
//!
//! The same crash always comes out the same, so nothing is filmed. A copy of all cars is kept from
//! once a second, and what was pressed since. Watching it is driving it again from there, and it
//! ends in exactly the wreck you have. Lamps, glass, bumpers and sparks come by themselves.

use crate::{
    camera::{CameraSet, Fixed, MainCamera},
    drive::{Drive, DriveSet, Driver},
    hud, touch,
    traffic::Others,
    world::TheRoad,
};
use ::traffic::Traffic;
use bevy::prelude::*;
use car::{Ground, Input, STEP};
use std::collections::VecDeque;

pub struct ReplayPlugin;

impl Plugin for ReplayPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn)
            .add_systems(Update, (press, pace).chain().before(DriveSet))
            .add_systems(Update, (words, film.after(CameraSet)).after(DriveSet));
    }
}

const SECOND: usize = (1.0 / STEP) as usize;
/// Steps shown before the crash and after it.
const BEFORE: usize = SECOND * 5 / 4;
const AFTER: usize = SECOND * 2;
/// So long one can ask for it.
const OFFERED: usize = SECOND * 8;
/// A crash is what puts this much into the metal, joules for each kilogram of the car: from about
/// 30 km/h. Scraping along a rail for two seconds comes to 7.6.
const CRASH: f32 = 8.7;

/// All cars as they were at one step.
struct Mark {
    step: usize,
    drive: Drive,
    others: Traffic,
}

/// The last seconds, ready to be driven again.
#[derive(Resource, Default)]
pub struct Tape {
    marks: VecDeque<Mark>,
    /// What each step since the first mark was driven with, whoever drove.
    pressed: VecDeque<Input>,
    /// Steps so far.
    now: usize,
    crash: Option<usize>,
    /// The step it shows next.
    playing: Option<usize>,
    /// Who drove when it went back, and goes on afterwards.
    driver: Driver,
    /// It has just gone back.
    pub rewound: bool,
    /// The mile has just been begun again: see `ghost.rs`.
    pub restarted: bool,
}

impl Tape {
    /// Seconds driven so far, whatever has been watched again.
    pub fn clock(&self) -> f64 {
        self.now as f64 * f64::from(STEP)
    }

    pub fn plays(&self) -> bool {
        self.playing.is_some()
    }

    /// One step of the physics: a new one, or one from the tape.
    pub fn step(&mut self, drive: &mut Drive, others: &mut Traffic, road: &TheRoad) {
        if let Some(step) = self.playing {
            let first = self.marks.front().map_or(0, |mark| mark.step);
            if let Some(input) = self.pressed.get(step - first) {
                drive.input = *input;
                drive.step(others, road);
                self.playing = Some(step + 1);
            }
            if step + 1 >= self.now {
                drive.driver = self.driver;
                self.forget();
            }
            return;
        }
        if self.crash.is_none() && self.now.is_multiple_of(SECOND) || self.marks.is_empty() {
            self.marks.push_back(Mark {
                step: self.now,
                drive: drive.clone(),
                others: others.clone(),
            });
            // Three reach back two seconds at least.
            if self.marks.len() > 3 {
                self.marks.pop_front();
                let first = self.marks[0].step;
                self.pressed
                    .drain(..self.pressed.len() - (self.now - first));
            }
        }
        let taken = drive.wreck.taken;
        drive.decide(others, road);
        drive.step(others, road);
        self.pressed.push_back(drive.input);
        self.now += 1;
        let before = self
            .marks
            .front()
            .map_or(taken, |mark| mark.drive.wreck.taken);
        if self.crash.is_none() && drive.wreck.taken - before > CRASH * drive.car.make.mass {
            self.crash = Some(self.now);
        }
        if self.crash.is_some_and(|crash| self.now > crash + OFFERED) {
            self.forget();
        }
    }

    /// Nothing before this can be watched again.
    pub fn forget(&mut self) {
        *self = Self {
            now: self.now,
            ..default()
        };
    }

    pub fn rewind(&mut self, drive: &mut Drive, others: &mut Traffic) {
        let Some(crash) = self.crash else { return };
        let mark = self.marks.iter().rev().find(|m| m.step + BEFORE <= crash);
        let Some(mark) = mark.or(self.marks.front()) else {
            return;
        };
        // Whoever was bent since then is whole again: another life, for what is drawn.
        let mut then = mark.others.clone();
        for (i, other) in then.others.iter_mut().enumerate() {
            other.life = others.others[i].life;
            if then.wrecks[i].version() != others.wrecks[i].version() {
                other.life ^= 1 << 31;
            }
        }
        let life = drive.life + 1;
        self.driver = drive.driver;
        *drive = mark.drive.clone();
        drive.life = life;
        // The tape drives.
        drive.driver = Driver::default();
        *others = then;
        self.playing = Some(mark.step);
        self.rewound = true;
    }

    /// Back to now, wherever it was.
    fn end(&mut self, drive: &mut Drive, others: &mut Traffic, road: &TheRoad) {
        while self.plays() {
            self.step(drive, others, road);
        }
    }

    /// Steps since the crash, while it plays.
    fn since(&self) -> Option<isize> {
        Some(self.playing? as isize - self.crash? as isize)
    }
}

/// V goes back; then any key ends it, or its end.
fn press(
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&Gamepad>,
    time: Res<Time<Virtual>>,
    road: Res<TheRoad>,
    (mut tape, mut drive, mut others): (ResMut<Tape>, ResMut<Drive>, ResMut<Others>),
) {
    tape.rewound = false;
    // Photo mode has stopped the time, and has the keys.
    if time.is_paused() {
        return;
    }
    let any = keys.get_just_pressed().len() > 0
        || pads
            .iter()
            .any(|pad| pad.get_just_pressed().next().is_some());
    if tape.plays() {
        if any || tape.since().is_some_and(|since| since > AFTER as isize) {
            tape.end(&mut drive, &mut others.0, &road);
        }
    } else if keys.just_pressed(KeyCode::KeyV)
        || pads
            .iter()
            .any(|pad| pad.just_pressed(GamepadButton::DPadUp))
    {
        tape.rewind(&mut drive, &mut others.0);
    }
}

/// Slow, and slower still while the metal folds.
fn pace(tape: Res<Tape>, mut time: ResMut<Time<Virtual>>) {
    let folds = -(SECOND as isize) / 12..SECOND as isize / 3;
    let speed = match tape.since() {
        None => 1.0,
        Some(since) if folds.contains(&since) => 0.12,
        Some(_) => 0.45,
    };
    if time.relative_speed() != speed {
        time.set_relative_speed(speed);
    }
}

/// Where somebody at the roadside would stand to see it: ahead and to one side, where nothing is in
/// the way.
fn stand(car: Transform, road: &TheRoad) -> Vec3 {
    let forward = car.forward().with_y(0.0).normalize_or(Vec3::NEG_Z);
    let right = forward.cross(Vec3::Y);
    let free = |spot: Vec3| {
        let between = (1..=6).map(|i| spot.lerp(car.translation, i as f32 * 0.1));
        between
            .filter(|p| road.solid(*p, 0.35).is_none_or(|hit| hit.1 <= 0.0))
            .count()
    };
    let spots = [(-4.6, 1.6), (4.6, 1.6), (-5.2, -0.5), (5.2, -0.5)].map(|(aside, ahead)| {
        let spot = car.translation + right * aside + forward * ahead;
        // Not under a lake.
        let lake = road.water(spot.x, spot.z).unwrap_or(f32::MIN);
        spot.with_y(road.at(spot.x, spot.z).height.max(lake) + 1.35)
    });
    // The first of the best.
    spots
        .into_iter()
        .rev()
        .max_by_key(|spot| free(*spot))
        .unwrap_or(spots[0])
}

fn film(
    mut commands: Commands,
    tape: Res<Tape>,
    drive: Res<Drive>,
    road: Res<TheRoad>,
    mut place: Local<Option<Vec3>>,
    camera: Single<(Entity, &mut Transform, &mut Projection), With<MainCamera>>,
) {
    let (camera, mut at, mut lens) = camera.into_inner();
    if !tape.plays() {
        if place.take().is_some() {
            commands.entity(camera).remove::<Fixed>();
        }
        return;
    }
    if place.is_none() {
        commands.entity(camera).insert(Fixed);
    }
    // It stands where the crash will be, which the way it's going tells.
    let pose = drive.pose();
    let ahead = tape
        .since()
        .map_or(0.0, |since| (-since).max(0) as f32 * STEP);
    let from = *place.get_or_insert_with(|| {
        let there = pose.translation + drive.car.vel * ahead;
        stand(pose.with_translation(there), &road)
    });
    *at = Transform::from_translation(from)
        .looking_at(pose.transform_point(Vec3::new(0.0, 0.55, -0.7)), Vec3::Y);
    if let Projection::Perspective(lens) = &mut *lens {
        lens.fov = 46f32.to_radians();
    }
}

#[derive(Component)]
struct Words;
#[derive(Component)]
struct Said;

fn spawn(mut commands: Commands) {
    commands
        .spawn((
            Words,
            Visibility::Hidden,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                bottom: px(34),
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .with_child((Said, hud::note("")));
}

fn words(
    tape: Res<Tape>,
    mut words: Single<&mut Visibility, With<Words>>,
    mut said: Single<&mut Text, With<Said>>,
) {
    // Once it's over, not in the middle of it.
    let asks = tape.crash.is_some_and(|crash| tape.now > crash + SECOND) && !tape.plays();
    let changed = words.set_if_neq(if asks {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    if changed {
        touch::offer(asks);
        // Chosen now: a laptop may have keys and a touch screen.
        said.0 = if touch::here() {
            "Watch  that again, slowly      Road  a whole car"
        } else {
            "V  watch that again, slowly      R  a whole car"
        }
        .into();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use robot::crash::Kind;

    /// At the tree, and into another car: the second time is the first, to the last bit.
    #[test]
    fn a_crash_comes_out_the_same_again() {
        for kind in [Kind::Tree, Kind::Rail, Kind::Car] {
            let road = TheRoad::default();
            let (mut drive, mut others) =
                Drive::before_crash(kind, 100.0, &road).expect("a place for it");
            let mut tape = Tape::default();
            for _ in 0..SECOND * 6 {
                tape.step(&mut drive, &mut others, &road);
            }
            let (pos, bent) = (drive.car.pos, *drive.wreck.moved());
            let theirs = others.others[0].car.pos;
            if kind == Kind::Rail {
                assert!(tape.crash.is_none(), "a scrape isn't worth it");
                continue;
            }
            tape.rewind(&mut drive, &mut others);
            assert!(tape.plays() && drive.wreck.version() == 0, "whole again");
            tape.end(&mut drive, &mut others, &road);
            assert_eq!(drive.car.pos, pos);
            assert_eq!(*drive.wreck.moved(), bent);
            assert_eq!(others.others[0].car.pos, theirs);
            assert!(!tape.plays());
        }
    }
}
