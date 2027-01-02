//! From where you see the car, and C, which changes it.

use crate::drive::Drive;
use bevy::{input::gamepad::Gamepad, prelude::*};

#[derive(Resource, Default, Clone, Copy, PartialEq, Eq)]
pub enum View {
    #[default]
    Chase,
    Bonnet,
}

pub fn change(
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&Gamepad>,
    (mut view, mut dry): (ResMut<View>, Local<Option<View>>),
    drive: Res<Drive>,
) {
    // Nobody films under water: from behind, until it's back on the road.
    let sinks = drive.car.water.under > 0.6;
    if sinks && *view != View::Chase {
        *dry = Some(*view);
        *view = View::Chase;
    } else if !sinks && let Some(before) = dry.take() {
        *view = before;
    }
    let pad = pads
        .iter()
        .any(|pad| pad.just_pressed(GamepadButton::North));
    if keys.just_pressed(KeyCode::KeyC) || pad {
        *view = match *view {
            View::Chase => View::Bonnet,
            View::Bonnet => View::Chase,
        };
    }
}
