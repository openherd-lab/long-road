//! Tells `crates/sound` what the car does, once a frame. In the browser `web/sound.js` plays it;
//! outside a browser the game is silent.

use crate::{
    drive::{Drive, DriveSet},
    front::Front,
};
use bevy::{input::gamepad::Gamepad, prelude::*};
use sound::{Drive as Heard, Ground, Smash};

pub struct SoundPlugin;

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Around>()
            .add_systems(Update, (tell, tell_around).after(DriveSet));
    }
}

/// What isn't the car. Each part of the game writes its own fields of `now`, every frame if it
/// likes; `thunder(metres)` goes with a flash.
#[derive(Resource, Default)]
pub struct Around {
    pub now: sound::Around,
    /// What was smashed since the last frame: add to it.
    pub smash: Smash,
    /// A flame burst out of the exhaust since the last frame, 0..1 strong.
    pub burst: f32,
    strikes: Vec<f32>,
    bangs: Vec<f32>,
}

impl Around {
    /// Lightning struck this many metres away. The thunder takes its time by itself.
    pub fn thunder(&mut self, metres: f32) {
        self.strikes.push(metres);
    }

    /// Fireworks burst this many metres away.
    pub fn bang(&mut self, metres: f32) {
        self.bangs.push(metres);
    }
}

fn tell_around(
    mut around: ResMut<Around>,
    keys: Res<ButtonInput<KeyCode>>,
    pads: Query<&Gamepad>,
    drive: Res<Drive>,
    (mut last, mut was_empty): (Local<Smash>, Local<bool>),
) {
    let horn =
        keys.pressed(KeyCode::KeyH) || pads.iter().any(|pad| pad.pressed(GamepadButton::LeftThumb));
    around.now.horn = f32::from(u8::from(horn));
    // You got out, or in.
    if std::mem::replace(&mut *was_empty, drive.empty) != drive.empty {
        around.now.door = 1.0;
    }
    play_around(&around.now, &around.strikes);
    around.bangs.drain(..).for_each(play_bang);
    around.strikes.clear();
    (around.now.door, around.now.ting) = (0.0, 0.0);
    let smash = std::mem::take(&mut around.smash);
    // Once more after the last, to say it's over.
    if smash != *last || smash != Smash::default() {
        play_smash(&smash);
    }
    *last = smash;
}

fn tell(
    drive: Res<Drive>,
    (time, front): (Res<Time<Virtual>>, Res<Front>),
    mut around: ResMut<Around>,
    mut before: Local<f32>,
) {
    let car = &drive.car;
    let mut heard = heard(car, *before);
    heard.burst = std::mem::take(&mut around.burst);
    // Whoever gets out turns the engine off.
    if drive.empty {
        heard.rpm = 0.0;
        heard.throttle = 0.0;
    }
    // Time stands still in photo mode, and the car waits in the title: no engine, no wind.
    if time.is_paused() || *front == Front::Title {
        heard.speed = 0.0;
        heard.rpm = 0.0;
        heard.throttle = 0.0;
        heard.slip_front = 0.0;
        heard.slip_rear = 0.0;
        heard.bump = 0.0;
        heard.pushed = 0.0;
        heard.burst = 0.0;
    }
    *before = car.felt.y;
    play(&heard);
}

/// What the car's state sounds like. `felt_before` is last frame's push up from the road.
pub fn heard(car: &car::Car, felt_before: f32) -> Heard {
    // Rubber starts to sing just before it lets go.
    let sliding = |a: usize, b: usize| {
        let worst = [a, b]
            .map(|i| car.wheels[i])
            .iter()
            .filter(|w| w.load > 50.0 && w.skid > 0.3)
            .fold(0.0f32, |most, w| most.max(w.slip));
        ((worst - 0.80) / 0.9).clamp(0.0, 1.0)
    };
    let load: f32 = car.wheels.iter().map(|w| w.load).sum();
    // Most of the wheels decide what the ground sounds like.
    let rough: f32 = car.wheels.iter().map(|w| w.rough).sum::<f32>() / 4.0;
    let jolt = (car.felt.y - felt_before).abs();
    Heard {
        speed: car.vel.length(),
        rpm: car.rpm,
        throttle: if car.shifting > 0.0 {
            0.0
        } else {
            car.throttle
        },
        gear: car.gear,
        slip_front: sliding(0, 1),
        slip_rear: sliding(2, 3),
        ground: match rough {
            r if r < 0.003 => Ground::Asphalt,
            r if r < 0.010 => Ground::Gravel,
            _ => Ground::Grass,
        },
        contact: (load / 9000.0).clamp(0.0, 1.0),
        bump: ((jolt - 1.2) / 8.0).max(car.thump / 6.0).clamp(0.0, 1.0),
        rub: car.bent.rub.iter().fold(0.0f32, |most, rub| most.max(*rub)) / car::MOST_RUB,
        weak: car.bent.weak,
        pushed: car.pushed,
        burst: 0.0,
    }
}

#[cfg(target_arch = "wasm32")]
fn play(d: &Heard) {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = longDetourSound)]
        fn long_detour_sound(
            speed: f32,
            rpm: f32,
            throttle: f32,
            gear: i32,
            slip_front: f32,
            slip_rear: f32,
            ground: i32,
            contact: f32,
            bump: f32,
            rub: f32,
            weak: f32,
            pushed: f32,
            burst: f32,
        );
    }
    long_detour_sound(
        d.speed,
        d.rpm,
        d.throttle,
        d.gear,
        d.slip_front,
        d.slip_rear,
        d.ground as i32,
        d.contact,
        d.bump,
        d.rub,
        d.weak,
        d.pushed,
        d.burst,
    );
}

#[cfg(not(target_arch = "wasm32"))]
fn play(_: &Heard) {}

#[cfg(target_arch = "wasm32")]
fn play_around(now: &sound::Around, strikes: &[f32]) {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = longDetourAround)]
        fn long_detour_around(
            rain: f32,
            horn: f32,
            right: f32,
            ahead: f32,
            speed: f32,
            rpm: f32,
            other_horn: f32,
            inside: f32,
            wiper: f32,
            wings: f32,
            step: f32,
            soft: f32,
            door: f32,
            away: f32,
            fire: f32,
            shore: f32,
            night: f32,
            train: f32,
            whistle: f32,
            cafe: f32,
            ting: f32,
        );
        #[wasm_bindgen(js_name = longDetourThunder)]
        fn long_detour_thunder(metres: f32);
    }
    long_detour_around(
        now.rain,
        now.horn,
        now.right,
        now.ahead,
        now.speed,
        now.rpm,
        now.other_horn,
        now.inside,
        now.wiper,
        now.wings,
        now.step,
        now.soft,
        now.door,
        now.away,
        now.fire,
        now.shore,
        now.night,
        now.train,
        now.whistle,
        now.cafe,
        now.ting,
    );
    for &metres in strikes {
        long_detour_thunder(metres);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn play_around(_: &sound::Around, _: &[f32]) {}

#[cfg(target_arch = "wasm32")]
fn play_bang(metres: f32) {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = longDetourBang)]
        fn long_detour_bang(metres: f32);
    }
    long_detour_bang(metres);
}

#[cfg(not(target_arch = "wasm32"))]
fn play_bang(_: f32) {}

#[cfg(target_arch = "wasm32")]
fn play_smash(now: &Smash) {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = longDetourSmash)]
        fn long_detour_smash(
            metal: f32,
            scrape: f32,
            glass: f32,
            plastic: f32,
            leaves: f32,
            water: f32,
            right: f32,
        );
    }
    long_detour_smash(
        now.metal,
        now.scrape,
        now.glass,
        now.plastic,
        now.leaves,
        now.water,
        now.right,
    );
}

#[cfg(not(target_arch = "wasm32"))]
fn play_smash(_: &Smash) {}
