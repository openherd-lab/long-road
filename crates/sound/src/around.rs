//! What isn't the car: rain on its roof, thunder, another car going by, and horns.

use crate::{
    dsp::{Glide, Noise, Svf},
    fire::Fire,
    lake::Lake,
    thunder::Thunder,
    train::Train,
};
use std::f32::consts::TAU;

/// What goes on around the car. The game sends this once a frame, like `Drive`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Around {
    /// 0..1: how hard it rains.
    pub rain: f32,
    /// Your own horn: 0 or 1.
    pub horn: f32,
    /// The nearest other car. Metres to the right of you, and ahead.
    pub right: f32,
    pub ahead: f32,
    /// Its metres a second, and its revs.
    pub speed: f32,
    pub rpm: f32,
    /// Its horn: 0 or 1.
    pub other_horn: f32,
    /// 1 in the driver's seat, 0 outside. The game has no view from there now, so it stays 0.
    pub inside: f32,
    /// Where the wipers are: 0 to 1 is once up and back, from 1 on they rest.
    pub wiper: f32,
    /// 0..1: how loud the wings of birds are that fly up.
    pub wings: f32,
    /// Your foot came down this frame: how hard, 0..1, and on what: 0 asphalt, 1 gravel, 2 grass, 3 water,
    /// 4 tiles, 5 planks.
    pub step: f32,
    pub soft: f32,
    /// Your car's door is opened this frame, and falls shut behind somebody: how loud, 0..1.
    pub door: f32,
    /// Metres from your car, on foot. Its radio fades.
    pub away: f32,
    /// How near a campfire is: 1 beside it, 0 out of earshot.
    pub fire: f32,
    /// How near the water is: 1 at its edge, 0 out of earshot. And how far the night has come, 0..1.
    pub shore: f32,
    pub night: f32,
    /// How near a train is, 0..1, and how loud its horn.
    pub train: f32,
    pub whistle: f32,
    /// How near the café's music is: 0 out of earshot, up to 0.5 outside its walls, 1 inside.
    pub cafe: f32,
    /// Once: 1 is the bell over a door, 2 a cup put down, and from 3 on a dog barks, at 4 loudest.
    pub ting: f32,
}

impl Default for Around {
    /// A dry day and an empty road.
    fn default() -> Self {
        Self {
            rain: 0.0,
            horn: 0.0,
            right: 0.0,
            ahead: 1000.0,
            speed: 0.0,
            rpm: 0.0,
            other_horn: 0.0,
            inside: 0.0,
            wiper: 99.0,
            wings: 0.0,
            step: 0.0,
            soft: 0.0,
            door: 0.0,
            away: 0.0,
            fire: 0.0,
            shore: 0.0,
            night: 0.0,
            train: 0.0,
            whistle: 0.0,
            cafe: 0.0,
            ting: 0.0,
        }
    }
}

pub(crate) const SOUND: f32 = 343.0;
/// Metres: farther than this another car is silent.
const EARSHOT: f32 = 80.0;

pub struct Surroundings {
    rain: [Rain; 2],
    raining: Glide,
    thunder: [Thunder; 3],
    other: Other,
    horn: Horn,
    wings: Wings,
    fire: Fire,
    lake: Lake,
    train: Train,
}

impl Surroundings {
    pub fn new(rate: f32) -> Self {
        Self {
            rain: [Rain::new(rate, 101), Rain::new(rate, 211)],
            raining: Glide::new(rate, 0.3),
            thunder: [307, 401, 503].map(|seed| Thunder::new(rate, seed)),
            other: Other::new(rate),
            horn: Horn::new(rate, 1.0),
            wings: Wings::new(rate),
            fire: Fire::new(rate),
            lake: Lake::new(rate),
            train: Train::new(rate),
        }
    }

    /// Lightning struck this many metres away. The sound takes its time.
    pub fn thunder(&mut self, metres: f32) {
        // A fourth at once takes the place of the oldest.
        if let Some(free) = self
            .thunder
            .iter_mut()
            .max_by(|a, b| a.age.total_cmp(&b.age))
        {
            free.strike(metres.clamp(30.0, 8000.0));
        }
    }

    pub fn next(&mut self, now: &Around) -> [f32; 2] {
        let raining = self.raining.next(now.rain.clamp(0.0, 1.0));
        let mut out = [0.0; 2];
        if raining > 1e-4 {
            for (out, rain) in out.iter_mut().zip(&mut self.rain) {
                *out += rain.next(raining);
            }
        }
        for thunder in &mut self.thunder {
            let [l, r] = thunder.next();
            out[0] += l;
            out[1] += r;
        }
        let [l, r] = self.other.next(now);
        let middle = self.horn.next(now.horn, 1.0) * 0.16
            + self.wings.next(now.wings)
            + self.fire.next(now.fire)
            + self.train.next(now.train, now.whistle);
        let lake = self.lake.next(now.shore, now.night);
        [out[0] + l + middle + lake[0], out[1] + r + middle + lake[1]]
    }
}

/// A steady wash, and the drops that hit the roof one by one.
struct Rain {
    noise: Noise,
    drops: Noise,
    drop: f32,
    wash: Svf,
    hiss: Svf,
    roof: Svf,
}

impl Rain {
    fn new(rate: f32, seed: u32) -> Self {
        Self {
            noise: Noise::new(seed),
            drops: Noise::new(seed + 7),
            drop: 0.0,
            wash: Svf::new(rate),
            hiss: Svf::new(rate),
            roof: Svf::new(rate),
        }
    }

    fn next(&mut self, rain: f32) -> f32 {
        let white = self.noise.next();
        self.drop *= 0.988;
        if self.drops.next() > 1.0 - 0.004 * rain {
            self.drop = self.drops.next().abs();
        }
        let wash = self.wash.next(white, 900.0, 0.5).band;
        let hiss = self.hiss.next(white, 4200.0, 0.6).band;
        let roof = self.roof.next(white * self.drop, 620.0, 1.3).band;
        rain * (0.22 * wash + 0.15 * hiss) + roof * 1.1 * rain.sqrt()
    }
}

/// A flock flying up: soft claps of air, a few birds' beats at once and never quite together.
struct Wings {
    rate: f32,
    loud: Glide,
    beats: [f32; 4],
    noise: Noise,
    air: Svf,
}

impl Wings {
    fn new(rate: f32) -> Self {
        Self {
            rate,
            loud: Glide::new(rate, 0.02),
            beats: [0.0, 0.3, 0.55, 0.8],
            noise: Noise::new(701),
            air: Svf::new(rate),
        }
    }

    fn next(&mut self, loud: f32) -> f32 {
        let loud = self.loud.next(loud.clamp(0.0, 1.0));
        if loud < 1e-4 {
            return 0.0;
        }
        let mut claps = 0.0;
        for (beat, hz) in self.beats.iter_mut().zip([7.1, 8.3, 9.2, 10.7]) {
            *beat = (*beat + hz / self.rate).fract();
            claps += (*beat * TAU).sin().max(0.0).powi(4);
        }
        let air = self.air.next(self.noise.next(), 1100.0, 0.7);
        (air.band + 0.4 * air.low) * claps * loud * 0.35
    }
}

/// Another car: its tyres, its engine, its horn, and how the pitch drops as it goes by.
struct Other {
    rate: f32,
    right: Glide,
    ahead: Glide,
    speed: Glide,
    rpm: Glide,
    far: f32,
    near: bool,
    closing: Glide,
    phase: f32,
    noise: Noise,
    roll: Svf,
    hiss: Svf,
    growl: Svf,
    horn: Horn,
}

impl Other {
    fn new(rate: f32) -> Self {
        Self {
            rate,
            right: Glide::new(rate, 0.05),
            ahead: Glide::new(rate, 0.05),
            speed: Glide::new(rate, 0.1),
            rpm: Glide::new(rate, 0.1),
            far: 1000.0,
            near: false,
            closing: Glide::new(rate, 0.05),
            phase: 0.0,
            noise: Noise::new(601),
            roll: Svf::new(rate),
            hiss: Svf::new(rate),
            growl: Svf::new(rate),
            horn: Horn::new(rate, 0.88),
        }
    }

    fn next(&mut self, now: &Around) -> [f32; 2] {
        let reach = now.right.hypot(now.ahead);
        if reach > EARSHOT * 1.5 {
            self.near = false;
            return [0.0; 2];
        }
        let right = self.right.next(now.right);
        let ahead = self.ahead.next(now.ahead);
        let (speed, rpm) = (self.speed.next(now.speed), self.rpm.next(now.rpm));
        let far = right.hypot(ahead);
        // Another car may have become the nearest one: a jump, not a speed.
        let closing = (self.far - far) * self.rate;
        let closing = if self.near && closing.abs() < 90.0 {
            closing
        } else {
            0.0
        };
        (self.far, self.near) = (far, true);
        let closing = self.closing.next(closing);
        let pitch = SOUND / (SOUND - closing);
        let loud = 3.0 / far.max(3.0) * ((EARSHOT - far) / 25.0).clamp(0.0, 1.0);
        if loud <= 0.0 {
            return [0.0; 2];
        }
        let v = speed / 27.8;
        self.phase = (self.phase + rpm / 20.0 * pitch / self.rate).fract();
        let t = self.phase * TAU;
        let puffs = t.sin() + 0.6 * (2.0 * t).sin() + 0.4 * (3.0 * t).sin() + 0.2 * (t * 5.0).sin();
        let white = self.noise.next();
        let growl = self.growl.next(puffs + 0.3 * white, 480.0 * pitch, 0.7).low;
        let roll = self.roll.next(white, 750.0 * pitch, 0.6).band;
        let hiss = self.hiss.next(white, 2600.0 * pitch, 0.6).band;
        let sum = 0.12 * growl
            + (0.45 * roll + 0.22 * hiss) * v.powf(1.3).min(2.0)
            + 0.30 * self.horn.next(now.other_horn, pitch);
        // The ear on its side hears it louder.
        let side = 0.6 * right / far.max(1.0);
        [1.0 - side, 1.0 + side].map(|ear| sum * loud * ear)
    }
}

/// Two trumpets a third apart.
struct Horn {
    rate: f32,
    tune: f32,
    phases: [f32; 2],
    on: Glide,
    bell: Svf,
}

impl Horn {
    fn new(rate: f32, tune: f32) -> Self {
        Self {
            rate,
            tune,
            phases: [0.0; 2],
            on: Glide::new(rate, 0.012),
            bell: Svf::new(rate),
        }
    }

    fn next(&mut self, on: f32, pitch: f32) -> f32 {
        let on = self.on.next(on.clamp(0.0, 1.0));
        if on < 1e-4 {
            return 0.0;
        }
        let mut sum = 0.0;
        for (phase, hz) in self.phases.iter_mut().zip([392.0, 494.0]) {
            *phase = (*phase + hz * self.tune * pitch / self.rate).fract();
            // A sine squeezed hard: brass, without the fold-over of a square's corners.
            sum += ((*phase * TAU).sin() * 2.5 + 0.4).tanh();
        }
        let bell = self.bell.next(sum, 1900.0, 0.9);
        (bell.low * 0.6 + bell.band * 0.5) * on
    }
}
