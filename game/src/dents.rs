//! Dents, and bumpers that come off. A knock pushes the metal in where it landed, on your car and
//! on the others. R puts you back on the road in a whole car.
//!
//! It costs nothing until something is hit. How the metal bends is in `look/bend.rs`.

mod brittle;
mod bumpers;
mod heard;
mod hub;
mod lamps;
mod panels;
mod shards;
mod wheels;

use self::bumpers::{Fallen, hang, rewind, tumble};
pub use self::{
    bumpers::{Bumper, MOST_FALLEN},
    heard::Ears,
    lamps::broken,
    panels::{Skin, furnish as hang_panels},
    shards::Shards,
};
use crate::{
    drive::{Drive, DriveSet},
    look::{Bends, Part, bent_tag, without},
    replay::Tape,
    sound::Around,
    sparks::Sparks,
    traffic::Others,
};
use bevy::{mesh::MeshTag, prelude::*, render::renderer::RenderQueue};
use car::Car;
use wreck::Wreck;

pub struct DentsPlugin;

impl Plugin for DentsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Fallen>()
            .init_resource::<panels::Panels>()
            .init_resource::<wheels::Rolling>()
            .init_resource::<hub::Hub>()
            .init_resource::<brittle::Pieces>()
            .add_plugins(shards::ShardsPlugin)
            .add_systems(PostStartup, brittle::cut)
            .add_systems(
                Update,
                (
                    rewind,
                    knocks,
                    brittle::snap,
                    bend,
                    hang,
                    panels::swing,
                    panels::show,
                    tumble,
                    lamps::shatter,
                    (
                        wheels::rewind,
                        wheels::part,
                        hub::show,
                        wheels::roll,
                        wheels::scrape,
                    )
                        .chain(),
                )
                    .chain()
                    .after(DriveSet),
            );
    }
}

/// On a car: what has happened to it.
#[derive(Component, Default)]
pub struct Battered {
    /// Which of the others; `None` is you.
    pub who: Option<usize>,
    /// Changes when it's another car, or a whole one again.
    life: u32,
    /// The shape of it that the graphics card knows, see `Wreck::version`.
    sent: u32,
    /// How far the front and the rear are folded, in metres, and at which version of the wreck.
    ends: [f32; 2],
    seen: u32,
    /// Joules in its metal at the last look.
    taken: f32,
    /// The side that was hit last, -1 left, 1 right: there a bumper lets go first.
    side: f32,
    dropped: [bool; 2],
    /// Which lamps had gone at the last look: front left and right, rear left and right.
    dark: [bool; 4],
    /// Which wheels had: front left and right, rear left and right.
    gone: [bool; 4],
    /// Which wheels are drawn as gone; `None` until they've been looked at in this life.
    bare: Option<[bool; 4]>,
    /// Which pieces had: see `brittle::snapped`.
    snapped: [bool; brittle::PIECES],
    wait: f32,
    /// Where it scrapes, in the car's frame, and seconds until that's over.
    scrape: (Vec3, f32),
}

impl Battered {
    pub fn who(who: usize) -> Self {
        Self {
            who: Some(who),
            life: u32::MAX,
            ..default()
        }
    }

    /// Takes over what a car had been through before a crash that's watched again: what broke then
    /// doesn't break once more.
    fn remember(&mut self, wreck: &Wreck) {
        self.look(wreck);
        self.dropped = self.ends.map(|end| end >= bumpers::FALLS);
        self.dark = broken(wreck);
        self.taken = wreck.taken;
    }

    fn look(&mut self, wreck: &Wreck) {
        if self.seen != wreck.version() {
            self.seen = wreck.version();
            self.ends = [Wreck::LOW.z, Wreck::HIGH.z].map(|z| folded(wreck, z));
        }
    }

    /// Sparks from where it scrapes.
    fn sparks(&mut self, car: &Car, dt: f32, sparks: &mut Sparks) {
        if self.scrape.1 <= 0.0 {
            return;
        }
        self.scrape.1 -= dt;
        let (origin, turn) = car.model();
        let arm = turn * self.scrape.0;
        let going = car.vel + car.ang.cross(arm);
        if going.length() > 4.0 {
            let floor = car.wheels[0].contact.y;
            let count = (going.length() * 12.0).min(240.0) * dt;
            sparks.throw(origin + arm, going, floor, count);
        }
    }

    /// Takes the car's hardest knock and writes it down.
    fn strike(&mut self, car: &mut Car, dt: f32) {
        if self.wait > 0.0 {
            self.wait -= dt;
            return;
        }
        let Some(knock) = car.knock.take() else {
            return;
        };
        if knock.speed > 0.15 {
            self.scrape = (knock.at, 0.12);
        }
        if knock.speed < SCRATCH {
            return;
        }
        // Scraping along a rail is a dent every now and then, not one a frame.
        self.wait = 0.15;
        if knock.at.z.abs() > 1.2 {
            self.side = if knock.at.x < 0.0 { -1.0 } else { 1.0 };
        }
    }
}

/// On a part of a car that bends with it.
#[derive(Component)]
pub struct Metal;

/// On lamps, which break: their glass and what shines behind it.
#[derive(Component)]
pub struct Lamp;

/// Slower knocks than this leave nothing, m/s.
const SCRATCH: f32 = 2.0;

/// What has happened to each car since the last frame.
fn knocks(
    time: Res<Time>,
    mut drive: ResMut<Drive>,
    mut others: ResMut<Others>,
    mut cars: Query<&mut Battered>,
    (mut sparks, mut around): (ResMut<Sparks>, ResMut<Around>),
    tape: Res<Tape>,
) {
    let ears = Ears::of(&drive);
    for mut hurt in &mut cars {
        let (car, wreck, life): (&mut Car, &Wreck, u32) = match hurt.who {
            None => {
                let drive = drive.bypass_change_detection();
                (&mut drive.car, &drive.wreck, drive.life)
            }
            Some(who) => {
                let traffic = &mut others.0;
                let other = &mut traffic.others[who];
                (&mut other.car, &traffic.wrecks[who], other.life)
            }
        };
        if hurt.life != life {
            car.knock = None;
            *hurt = Battered {
                who: hurt.who,
                life,
                ..default()
            };
            if tape.rewound {
                hurt.remember(wreck);
            }
            continue;
        }
        hurt.look(wreck);
        // In photo mode time stands still, and a scrape with it.
        if time.delta_secs() > 0.0 {
            hurt.heard(car, wreck, &ears, &mut around);
        }
        hurt.sparks(car, time.delta_secs(), &mut sparks);
        hurt.strike(car, time.delta_secs());
    }
}

/// How far this end of a car is folded, in metres: the most at its corners and its middle.
fn folded(wreck: &Wreck, z: f32) -> f32 {
    [-0.7, 0.0, 0.7]
        .map(|x| wreck.folded_at(Vec3::new(x, 0.45, z)).length())
        .into_iter()
        .fold(0.0, f32::max)
}

/// The cars whose metal has moved go to the graphics card, and their parts learn that they're bent.
fn bend(
    mut commands: Commands,
    drive: Res<Drive>,
    others: Res<Others>,
    mut cars: Query<(&mut Battered, &Children)>,
    metal: Query<(Option<&Bumper>, Has<Lamp>, Option<&MeshTag>), With<Metal>>,
    (bends, queue): (Res<Bends>, Res<RenderQueue>),
) {
    for (mut hurt, children) in &mut cars {
        let slot = hurt.who.map_or(0, |who| who + 1);
        let wreck = hurt.who.map_or(&drive.wreck, |who| &others.0.wrecks[who]);
        let version = wreck.version();
        if version != 0 && hurt.sent != version {
            bends.send(&queue, slot, wreck.moved());
        }
        hurt.sent = version;
        for &child in children {
            let Ok((bumper, lamp, has)) = metal.get(child) else {
                continue;
            };
            // Yours always has its number, for the dirt on it.
            let wanted = if version == 0 && slot > 0 {
                MeshTag::new(0)
            } else {
                let part = match bumper {
                    Some(Bumper(0, _)) => Part::FrontBumper,
                    Some(_) => Part::RearBumper,
                    None if lamp => Part::Lamp,
                    None => Part::Body,
                };
                without(bent_tag(slot, part, version != 0), hurt.snapped)
            };
            // Most have none, which is the same as 0.
            if has.map_or(0, |tag| tag.value) != wanted.value {
                commands.entity(child).insert(wanted);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::TheRoad;
    use car::STEP;
    use robot::crash::Kind;

    /// A car that was a wreck, without its front bumper, before the crash that's watched again.
    #[test]
    fn what_broke_before_doesnt_break_again() {
        let road = TheRoad::default();
        let (mut drive, mut others) =
            Drive::before_crash(Kind::Corner, 100.0, &road).expect("a tree");
        for _ in 0..(6.0 / STEP) as usize {
            drive.decide(&others, &road);
            drive.step(&mut others, &road);
        }
        let mut hurt = Battered::default();
        hurt.remember(&drive.wreck);
        assert!(hurt.taken > 0.0 && hurt.dropped[0], "{} J", hurt.taken);
        assert_eq!(hurt.dark, broken(&drive.wreck));
        let (car, mut around) = (&drive.car, Around::default());
        hurt.heard(car, &drive.wreck, &Ears::of(&drive), &mut around);
        assert_eq!(around.smash.metal, 0.0, "an old crash is heard again");
    }
}
