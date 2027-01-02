//! What's said to somebody who could get out, or has: the keys, or what thumbs do.

use super::{Walk, boat::Boat};
use crate::{drive::Drive, hud, touch};
use bevy::prelude::*;

#[derive(Component)]
pub struct Words;
#[derive(Component)]
pub struct Said;

pub fn spawn(mut commands: Commands) {
    commands
        .spawn((
            Words,
            Visibility::Hidden,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                right: px(0),
                bottom: px(92),
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .with_child((Said, hud::note("")));
}

const HOW: &str = "W A S D to walk    mouse to look    Shift to run    Space to jump";
const THUMBS: &str = "Your left thumb walks, all the way up to run. Your right thumb looks around";
const OARS: &str = "Your left thumb rows, your right thumb looks around";
const ROW: &str = "W A S D to row    F at the shore to get out";
const IN: &str = "F  get in";
const LAND: &str = "F  get out";
const OUT: &str = "F  get out and walk";

pub fn words(
    drive: Res<Drive>,
    time: Res<Time<Virtual>>,
    mut walk: ResMut<Walk>,
    boat: Res<Boat>,
    mut shown: Single<&mut Visibility, With<Words>>,
    mut said: Single<&mut Text, With<Said>>,
) {
    let stands = drive.car.vel.length() < 0.3 && !drive.driver.drives();
    walk.stood = if stands {
        walk.stood + time.delta_secs()
    } else {
        0.0
    };
    let words = if walk.out {
        if walk.since < 7.0 {
            Some(if boat.aboard { ROW } else { HOW })
        } else if boat.aboard {
            walk.door.then_some(LAND)
        } else {
            walk.door.then_some(IN)
        }
    } else {
        // For a few seconds where you stopped on the way, until you've done it once. The start
        // has words of its own.
        // A race is no place for a walk.
        let stopped = !crate::track::is_alone()
            && drive.way != road::Way::Lap
            && drive.s > 60.0
            && (1.5..7.5).contains(&walk.stood)
            && !walk.knows;
        stopped.then_some(OUT)
    };
    // With thumbs there's a button for F, and it says what it does.
    let words = if touch::here() {
        match words {
            Some(HOW) => Some(THUMBS),
            Some(ROW) => Some(OARS),
            _ => None,
        }
    } else {
        words
    };
    shown.set_if_neq(if words.is_some() {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    if let Some(words) = words
        && said.0 != words
    {
        said.0 = words.into();
    }
}

/// Tells the page where you are, for what the thumbs have, and what F would do now.
pub fn tell(walk: Res<Walk>, boat: Res<Boat>, mut told: Local<Option<(u32, u32)>>) {
    let door = match (walk.door, walk.out && !boat.aboard) {
        (false, _) => 0,
        (true, true) => 1,
        (true, false) => 2,
    };
    let place = u32::from(walk.out) + u32::from(walk.out && boat.aboard);
    if *told != Some((place, door)) {
        *told = Some((place, door));
        touch::afoot(place, door);
    }
}
