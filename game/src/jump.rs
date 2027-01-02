//! From the map to another place: the car stands there, whole, and the others on the road are new.
//! The page asks, in `web/jump.js`, and has made the picture dark before it does.

use crate::{
    camera::Rig,
    drive::{Drive, DriveSet},
    look::Mirror,
    replay::Tape,
    track::Waiting,
    traffic::Others,
    walk::{Boat, Walk},
    world::TheRoad,
};
use ::traffic::Traffic;
use bevy::prelude::*;
use road::Way;

pub struct JumpPlugin;

impl Plugin for JumpPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, jump.before(DriveSet));
    }
}

/// Nobody else is nearer than that at first, metres.
const CLEAR: f32 = 120.0;
/// So many metres of a road are a number of their own to the page: see `web/jump.js`.
const APART: f64 = 1e6;

fn jump(
    road: Res<TheRoad>,
    (mut drive, mut others, mut tape): (ResMut<Drive>, ResMut<Others>, ResMut<Tape>),
    (mut walk, mut boat, mut rig): (ResMut<Walk>, ResMut<Boat>, ResMut<Rig>),
    (mut photos, mut mirror): (Option<ResMut<Waiting>>, ResMut<Mirror>),
) {
    let loading = photos.as_ref().is_some_and(|photos| photos.hurries);
    let Some((way, along)) = understood(asked(loading)) else {
        return;
    };
    // The track's photographs come while it's dark, and the page waits for them.
    if let Some(photos) = photos.as_mut().filter(|_| way != Way::Long) {
        photos.hurries = true;
    }
    drive.jump_to(way, along, &road);
    mirror.comes_at_once();
    walk.back_in();
    boat.aboard = false;
    *rig = Rig::default();
    tape.forget();
    others.0 = Traffic::new(&road.0, drive.s, CLEAR, 11);
    // Another life, for what is drawn.
    for other in &mut others.0.others {
        other.life ^= drive.life << 20;
    }
}

/// The road and the metres along it, in one number; below nothing if nobody wants to go anywhere.
fn understood(asked: f64) -> Option<(Way, f32)> {
    if asked.is_nan() || asked < 0.0 {
        return None;
    }
    let way = [Way::Long, Way::Side, Way::Lap]
        .into_iter()
        .find(|way| *way as u32 == (asked / APART) as u32)?;
    Some((way, (asked % APART) as f32))
}

/// What the page wants; it stays dark as long as something is `loading`.
#[cfg(target_arch = "wasm32")]
fn asked(loading: bool) -> f64 {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = longDetourJump)]
        fn long_detour_jump(loading: bool) -> f64;
    }
    long_detour_jump(loading)
}

#[cfg(not(target_arch = "wasm32"))]
fn asked(_loading: bool) -> f64 {
    -1.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_understands_the_page() {
        assert!(understood(-1.0).is_none() && understood(f64::NAN).is_none());
        assert!(understood(7e6).is_none());
        assert!(understood(1240.0) == Some((Way::Long, 1240.0)));
        assert!(understood(1_000_300.0) == Some((Way::Side, 300.0)));
        assert!(understood(2_004_100.5) == Some((Way::Lap, 4100.5)));
    }
}
