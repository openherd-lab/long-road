//! Smoke, dust and steam: soft balls that rise and spread.

use crate::{camera::MainCamera, drive::Drive, look::Weather, replay::Tape, world::TheRoad};
use bevy::prelude::*;
use car::Wheel;
use road::Surface;

pub const PUFFS: usize = 160;
/// What exhausts breathe out has its own few: each frame that shows one puff sends the card all there's
/// room for, and a car in the rain always breathes.
pub const BREATHS: usize = 20;
/// As many as a broken radiator has in the air at once.
pub const STEAMS: usize = 48;

/// Which of them it draws.
#[derive(Component, Clone, Copy, PartialEq)]
pub enum PuffMesh {
    Dirt,
    Breath,
    Steam,
}

#[derive(Resource)]
pub struct Breath(pub Puffs);

impl Default for Breath {
    fn default() -> Self {
        Self(Puffs::holding(BREATHS))
    }
}

/// From under a folded bonnet.
#[derive(Resource)]
pub struct Steam(pub Puffs);

impl Default for Steam {
    fn default() -> Self {
        Self(Puffs::holding(STEAMS))
    }
}

#[derive(Clone, Copy, Default)]
struct Puff {
    at: Vec3,
    going: Vec3,
    colour: Vec3,
    strength: f32,
    /// 0 to 1; 1 and over is gone.
    age: f32,
    life: f32,
    /// 0 for dust that hangs in the air, 1 for mud that falls in small pieces.
    heavy: f32,
    /// How large, beside dust from a wheel.
    wide: f32,
}

#[derive(Resource)]
pub struct Puffs {
    all: Vec<Puff>,
    next: usize,
    due: [f32; 4],
    seed: u32,
}

impl Default for Puffs {
    fn default() -> Self {
        Self::holding(PUFFS)
    }
}

impl Puffs {
    fn holding(most: usize) -> Self {
        let gone = Puff {
            age: 1.0,
            life: 1.0,
            ..default()
        };
        Self {
            all: vec![gone; most],
            next: 0,
            due: [0.0; 4],
            seed: 7,
        }
    }

    pub fn any(&self) -> bool {
        self.all.iter().any(|puff| puff.age < 1.0)
    }

    fn add(&mut self, dirt: &Dirt, wheel: &Wheel, vel: Vec3) {
        let jitter = Vec3::new(self.random(), self.random() * 0.3, self.random());
        self.all[self.next] = Puff {
            at: wheel.contact + Vec3::Y * 0.15 + jitter * 0.3,
            going: vel * (0.25 + 0.35 * dirt.heavy)
                + jitter * (1.6 + 2.0 * dirt.heavy)
                + Vec3::Y * (0.7 + 2.6 * dirt.heavy),
            colour: dirt.colour,
            strength: dirt.strength,
            heavy: dirt.heavy,
            age: 0.0,
            life: dirt.life * (1.0 + self.random() * 0.5),
            wide: 1.0,
        };
        self.next = (self.next + 1) % self.all.len();
    }

    /// Steam from something hot here, that goes this fast. Some thirty hang over each other above a car
    /// that stands, so each is thin: one sees what's behind them all. And it's darker than the sky
    /// that lights it, or it would seem to glow.
    pub fn rise(&mut self, at: Vec3, vel: Vec3) {
        let jitter = Vec3::new(self.random(), self.random() * 0.3, self.random());
        self.all[self.next] = Puff {
            at: at + jitter * 0.5 - Vec3::Y * 0.2,
            going: vel * 0.5 + jitter * 0.5 + Vec3::Y * 1.1,
            colour: Vec3::splat(0.58),
            strength: 0.24,
            age: 0.0,
            life: 2.5 + self.random(),
            heavy: 0.0,
            wide: 0.9 + 0.4 * self.random(),
        };
        self.next = (self.next + 1) % self.all.len();
    }

    /// A breath out of an exhaust that points this way: in cold, wet air one sees it.
    pub fn breathe(&mut self, at: Vec3, out: Vec3, vel: Vec3, strength: f32) {
        let jitter = Vec3::new(self.random(), self.random() * 0.5, self.random());
        self.all[self.next] = Puff {
            at,
            going: vel + out * (1.6 + 1.2 * self.random()) + jitter * 0.5 + Vec3::Y * 0.45,
            colour: Vec3::splat(0.80),
            strength,
            age: 0.0,
            life: 1.1 + self.random() * 0.6,
            heavy: 0.0,
            wide: 0.24 + 0.10 * self.random(),
        };
        self.next = (self.next + 1) % self.all.len();
    }

    /// Fine spray over a lake.
    pub fn spray(&mut self, at: Vec3, going: Vec3, strength: f32) {
        for part in [0.5, 0.9] {
            let jitter = Vec3::new(self.random(), self.random() * 0.3, self.random());
            self.all[self.next] = Puff {
                at: at + jitter * 0.8 - Vec3::Y * 0.2,
                going: going * part + jitter * 1.5,
                colour: Vec3::splat(0.95),
                strength: 0.25 + 0.4 * strength,
                age: 0.0,
                life: 0.8 + self.random() * 0.4,
                heavy: 0.0,
                wide: 1.0,
            };
            self.next = (self.next + 1) % self.all.len();
        }
    }

    /// Where their corners are after this time and how they look, if there are any.
    fn step(&mut self, dt: f32, camera: &Transform) -> Option<(Vec<[f32; 3]>, Vec<[f32; 4]>)> {
        let (mut positions, mut colours) = (
            vec![[0.0; 3]; self.all.len() * 4],
            vec![[0.0; 4]; self.all.len() * 4],
        );
        let mut any = false;
        for (i, puff) in self.all.iter_mut().enumerate() {
            puff.age += dt / puff.life;
            if puff.age >= 1.0 {
                continue;
            }
            any = true;
            puff.at += puff.going * dt;
            puff.going *= 1.0 - (1.8 * (1.0 - 0.7 * puff.heavy) * dt).min(1.0);
            puff.going.y -= 9.8 * puff.heavy * dt;
            let size = puff.wide * (0.25 + 1.5 * puff.age.sqrt()).lerp(0.07, puff.heavy);
            // Each turned its own way, and slowly on: a round one doesn't show it, a torn one does.
            let way = i as f32 * 2.4 + puff.age * 0.9;
            let (right, up) = (
                (camera.right() * way.cos() + camera.up() * way.sin()) * size,
                (camera.up() * way.cos() - camera.right() * way.sin()) * size,
            );
            // It rests on the ground, not in it.
            let at = puff.at + Vec3::Y * size * 0.75;
            // Not in the driver's eyes.
            let clear = ((at.distance(camera.translation) - 1.2) / 1.5).clamp(0.0, 1.0);
            let fade =
                puff.strength * (1.0 - puff.age).powi(2) * (puff.age * 12.0).min(1.0) * clear;
            // Too faint to see is still drawn, unless it's left out.
            if fade < 0.006 {
                continue;
            }
            let nearer = in_front(at.distance(camera.translation), size);
            for (j, corner) in [-right + up, right + up, -right - up, right - up]
                .into_iter()
                .enumerate()
            {
                positions[i * 4 + j] =
                    (camera.translation + (at + corner - camera.translation) * nearer).to_array();
                colours[i * 4 + j] = [puff.colour.x, puff.colour.y, puff.colour.z, fade];
            }
        }
        any.then_some((positions, colours))
    }

    /// -0.5 to 0.5.
    fn random(&mut self) -> f32 {
        self.seed = self
            .seed
            .wrapping_mul(1_664_525)
            .wrapping_add(1_013_904_223);
        (self.seed >> 16) as f32 / 65_535.0 - 0.5
    }
}

/// What a wheel throws up where it is.
struct Dirt {
    /// Puffs a second.
    rate: f32,
    colour: Vec3,
    strength: f32,
    life: f32,
    heavy: f32,
}

impl Dirt {
    /// Of a wheel that `skid`s at this `speed`, on ground that's dry (0) to `wet` (1).
    fn new(surface: Surface, skid: f32, speed: f32, wet: f32) -> Self {
        let rolling = (speed - 5.0).max(0.0);
        let (rate, colour, strength, life) = match surface {
            Surface::Asphalt => ((skid - 3.0) * 5.0, Vec3::new(0.75, 0.73, 0.72), 0.22, 1.3),
            Surface::Gravel => (
                rolling * 1.4 + skid * 3.0,
                Vec3::new(0.55, 0.45, 0.34),
                0.30,
                1.9,
            ),
            Surface::Grass => (
                rolling * 0.8 + skid * 2.5,
                Vec3::new(0.46, 0.38, 0.26),
                0.24,
                1.5,
            ),
        };
        if wet > 0.3 {
            return Self {
                // Rubber doesn't smoke in the wet: what comes up is water, see storm/water.rs.
                rate: if surface == Surface::Asphalt {
                    0.0
                } else {
                    rate
                },
                colour: colour * 0.3,
                strength: 0.8,
                life: 0.7,
                heavy: 1.0,
            };
        }
        Self {
            rate,
            colour,
            strength,
            life,
            heavy: 0.0,
        }
    }
}

/// When a crash is watched again, its smoke and steam aren't there yet.
pub fn rewind(
    tape: Res<Tape>,
    (mut puffs, mut breath, mut steam): (ResMut<Puffs>, ResMut<Breath>, ResMut<Steam>),
) {
    if tape.rewound {
        *puffs = Puffs::default();
        *breath = Breath::default();
        *steam = Steam::default();
    }
}

pub fn throw(
    drive: Res<Drive>,
    road: Res<TheRoad>,
    weather: Res<Weather>,
    time: Res<Time>,
    mut puffs: ResMut<Puffs>,
) {
    let wet = weather.wet.max(road.0.storm(drive.s));
    let dt = time.delta_secs().min(0.1);
    let car = &drive.car;
    for (i, wheel) in car.wheels.iter().enumerate() {
        if wheel.load < 100.0 {
            continue;
        }
        let ground = road.0.ground(wheel.contact.x, wheel.contact.z);
        let dirt = Dirt::new(ground.surface, wheel.skid, car.vel.length(), wet);
        puffs.due[i] += dirt.rate.clamp(0.0, 30.0) * dt;
        while puffs.due[i] >= 1.0 {
            puffs.due[i] -= 1.0;
            puffs.add(&dirt, wheel, car.vel);
        }
    }
}

/// A puff is flat, and what stands in it would cut it along a hard line. So it's drawn in front of
/// that, nearer to the camera by its own radius, and as much smaller: on the screen it's the same.
fn in_front(far: f32, radius: f32) -> f32 {
    1.0 - (radius / far.max(0.01)).min(0.5)
}

/// Moves them on and draws them.
pub fn show(
    time: Res<Time>,
    camera: Single<&Transform, With<MainCamera>>,
    (mut dirt, mut breath, mut steam): (ResMut<Puffs>, ResMut<Breath>, ResMut<Steam>),
    mut drawn: Query<(&PuffMesh, &Mesh3d, &mut Visibility)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut shown: Local<[bool; 3]>,
) {
    let dt = time.delta_secs().min(0.1);
    for (which, mesh, mut visible) in &mut drawn {
        let (puffs, shown) = match which {
            PuffMesh::Dirt => (&mut *dirt, &mut shown[0]),
            PuffMesh::Breath => (&mut breath.0, &mut shown[1]),
            PuffMesh::Steam => (&mut steam.0, &mut shown[2]),
        };
        let now = puffs.step(dt, &camera);
        // Nothing to see costs nothing.
        if now.is_some() != *shown {
            *shown = now.is_some();
            *visible = if *shown {
                Visibility::Visible
            } else {
                Visibility::Hidden
            };
        }
        if let Some((positions, colours)) = now
            && let Some(mut mesh) = meshes.get_mut(&mesh.0)
        {
            mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
            mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colours);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wet_ground_gives_mud_and_no_smoke() {
        let thrown = |surface, wet| Dirt::new(surface, 8.0, 20.0, wet);
        assert!(thrown(Surface::Asphalt, 0.0).rate > 0.0, "rubber smokes");
        assert!(thrown(Surface::Asphalt, 1.0).rate <= 0.0);
        assert!(thrown(Surface::Grass, 1.0).heavy > thrown(Surface::Grass, 0.0).heavy);
    }

    /// A car that stands and steams as hard as it can, for five seconds.
    #[test]
    fn one_sees_through_steam() {
        let mut steam = Steam::default().0;
        let camera = Transform::from_xyz(0.0, 1.0, 9.0);
        let mut through = 1.0;
        for step in 0..300 {
            if step % 5 == 0 {
                steam.rise(Vec3::Y, Vec3::ZERO);
            }
            let (_, colours) = steam.step(1.0 / 60.0, &camera).expect("one sees it");
            // As if all lay over each other, each as thick as its wisps are on the whole.
            through = colours
                .iter()
                .step_by(4)
                .map(|c| 1.0 - 0.4 * c[3])
                .product();
        }
        assert!((0.2..0.5).contains(&through), "{through} of what's behind");
    }

    #[test]
    fn breath_sends_the_card_little_and_goes_away() {
        let mut breath = Breath::default().0;
        for _ in 0..3 * BREATHS {
            breath.breathe(Vec3::ZERO, Vec3::Z, Vec3::ZERO, 0.4);
        }
        let camera = Transform::from_xyz(0.0, 1.0, 5.0);
        let (positions, _) = breath.step(0.016, &camera).expect("one sees it");
        assert!(positions.len() <= 80);
        let gone = (0..60).any(|_| breath.step(0.1, &camera).is_none());
        assert!(gone && !breath.any());
    }

    #[test]
    fn a_puff_is_drawn_in_front_of_what_stands_in_it() {
        assert!((8.0 * in_front(8.0, 1.5) - 6.5).abs() < 1e-4);
        assert!(in_front(0.0, 1.5) > 0.0, "never behind the camera");
    }
}
