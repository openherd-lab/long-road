//! `?place=track` in the page's address (`LONG_DETOUR_PLACE=track` without a page): a race track
//! instead of the long road, in the rain, `?at=` metres from its start line. The lap itself is
//! `crates/road/src/lap.rs`. It's there to be held beside another game on a track like it, frame by
//! frame. Nothing of it is made on the long road.

mod across;
mod around;
mod balloon;
mod behind;
pub mod coming;
mod ground;
mod hides;
mod light;
mod models;
mod parked;
mod people;
mod pieces;
mod pits;
mod place;
mod shape;
mod signs;
mod stand;
mod surface;

pub use surface::Waiting;

use crate::{
    camera::CameraSet,
    drive::Drive,
    look::{Always, leaves_out},
    traffic::Others,
    world::{TheRoad, TheTrack},
};
use bevy::{camera::visibility::VisibilitySystems, prelude::*};
use road::{Road, Way};
use std::sync::OnceLock;

pub struct TrackPlugin;

impl Plugin for TrackPlugin {
    fn build(&self, app: &mut App) {
        let world = app.world().get_resource::<TheRoad>();
        let track = if let Some(track) = world.and_then(|road| TheTrack::beside(&road.0)) {
            track
        } else if asked() {
            // Before anything looks at the road.
            app.insert_resource(TheRoad(Road::track()))
                .insert_resource(Always::grey(1.0))
                .add_systems(PostStartup, alone);
            TheTrack::alone()
        } else {
            return;
        };
        app.insert_resource(track)
            .add_plugins(surface::SurfacePlugin)
            .add_systems(PostStartup, coming::plan)
            .add_systems(Update, coming::come.after(CameraSet));
        if !leaves_out("allhidden") {
            app.add_systems(
                PostUpdate,
                hides::leave_out.after(VisibilitySystems::CheckVisibility),
            );
        }
    }
}

/// Nobody else drives here yet. They stay where they are, far away: see `Drive::step`.
fn alone(mut drive: ResMut<Drive>, mut others: ResMut<Others>) {
    drive.alone = true;
    for other in &mut others.0.others {
        other.car.pos.y -= 9000.0;
        other.before = other.car;
    }
}

/// Whether the game began on the race track. It stays so until the page starts anew.
pub fn asked() -> bool {
    static ASKED: OnceLock<bool> = OnceLock::new();
    *ASKED.get_or_init(|| place() == "track")
}

/// Whether there's only the track, and no long road beside it: `?place=track&try=alone`.
pub fn is_alone() -> bool {
    static ALONE: OnceLock<bool> = OnceLock::new();
    *ALONE.get_or_init(|| asked() && leaves_out("alone"))
}

/// The road the game begins on: `?place=side` is the side road.
pub fn starts_on() -> Way {
    match place().as_str() {
        "track" => Way::Lap,
        "side" => Way::Side,
        _ => Way::Long,
    }
}

#[cfg(target_arch = "wasm32")]
fn place() -> String {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = longDetourPlace)]
        fn long_detour_place() -> String;
    }
    long_detour_place()
}

#[cfg(not(target_arch = "wasm32"))]
fn place() -> String {
    std::env::var("LONG_DETOUR_PLACE").unwrap_or_default()
}
