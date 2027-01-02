//! Tells the page where the car is: for the map, and so that a slow frame has a place, see `?smooth`.

use super::Drive;
use crate::world::TheRoad;
use bevy::prelude::*;
use car::STEP;
use road::Way;

pub fn tell(drive: Res<Drive>, road: Res<TheRoad>) {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = longDetourHere)]
        fn long_detour_here(s: f32);
        #[wasm_bindgen(js_name = longDetourAt)]
        fn long_detour_at(way: u32, along: f32, x: f32, z: f32, fx: f32, fz: f32);
    }
    // Where it's drawn, a little before the newest step.
    let here = match drive.way {
        Way::Long => drive.s,
        _ => drive.along,
    };
    long_detour_here(here - drive.car.speed() * (STEP - drive.left));
    // On the map every round of the miles is the first.
    let at = drive.car.pos - road.0.began(drive.s);
    let along = match drive.way {
        Way::Long => drive.along.rem_euclid(road.0.len() as f32 * road::MILE),
        _ => drive.along,
    };
    let ahead = drive.car.forward();
    long_detour_at(drive.way as u32, along, at.x, at.z, ahead.x, ahead.z);
}
