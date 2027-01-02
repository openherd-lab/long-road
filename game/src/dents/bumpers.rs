//! Bumpers that hang, fall off and tumble down the road.

use super::Battered;
use crate::{
    drive::Drive,
    look::{Bends, CarMaterial, Part, bent_tag},
    replay::Tape,
    sparks::Sparks,
    traffic::Others,
    tumble::{Body, Shape},
    world::TheRoad,
};
use bevy::{ecs::system::SystemParam, prelude::*, render::renderer::RenderQueue};
use car::{Car, Ground};
use wreck::Wreck;

/// 0 the front one, 1 the rear one. Its mesh is around its own middle.
#[derive(Component)]
pub struct Bumper(pub usize, pub Vec3);

/// A bumper hangs from one end when its end of the car is folded this far, and falls off at that,
/// in metres.
const HANGS: f32 = 0.10;
pub const FALLS: f32 = 0.30;
/// Bumpers on the road, the newest over the oldest.
#[derive(Resource, Default)]
pub struct Fallen {
    all: [Option<Entity>; MOST_FALLEN],
    next: usize,
}

pub const MOST_FALLEN: usize = 10;

/// What it takes to leave a bumper on the road.
#[derive(SystemParam)]
pub struct Leaving<'w, 's> {
    commands: Commands<'w, 's>,
    fallen: ResMut<'w, Fallen>,
    bends: Res<'w, Bends>,
    queue: Res<'w, RenderQueue>,
}

impl Leaving<'_, '_> {
    /// It stays as bent as it came off, whatever becomes of its car.
    fn leave(&mut self, end: usize, wreck: &Wreck, bumper: impl Bundle) {
        let part = if end == 0 {
            Part::FrontBumper
        } else {
            Part::RearBumper
        };
        self.lay(wreck, |commands, slot| {
            commands.spawn((bumper, bent_tag(slot, part, true))).id()
        });
    }

    /// `spawn` makes something of a car that's bent as `wreck` is. The oldest thing on the road
    /// goes for it.
    pub fn lay(&mut self, wreck: &Wreck, spawn: impl FnOnce(&mut Commands, usize) -> Entity) {
        let place = self.fallen.next;
        self.fallen.next = (place + 1) % MOST_FALLEN;
        let slot = Bends::fallen(place);
        self.bends.send(&self.queue, slot, wreck.moved());
        let new = spawn(&mut self.commands, slot);
        if let Some(old) = self.fallen.all[place].replace(new) {
            self.commands.entity(old).despawn();
        }
    }
}

#[derive(Component)]
pub struct Loose {
    /// Where it touches the road, around its middle.
    corners: [Vec3; 5],
    body: Body,
}

impl Loose {
    /// The one at this `end`, letting go of `car` drawn at `pose`, last hit on this `side`.
    fn off(car: &Car, pose: &Transform, from: Transform, (end, side): (usize, f32)) -> Self {
        let out = pose.rotation * if end == 0 { Vec3::NEG_Z } else { Vec3::Z };
        let arm = from.translation - car.pos;
        Self {
            corners: corners(if end == 0 { 0.35 } else { -0.35 }),
            body: Body {
                vel: (car.vel + car.ang.cross(arm)) * 0.8 + out * 1.5 + Vec3::Y * 2.2,
                ang: car.ang + pose.rotation * Vec3::new(3.0, 1.5 * side, 2.5),
                still: 0.0,
            },
        }
    }
}

impl Loose {
    /// A panel with its middle `at`, which `car` throws `out`, in the car's frame. It touches the
    /// road with its `corners`.
    pub fn panel(car: &Car, at: Vec3, out: Vec3, corners: [Vec3; 5]) -> Self {
        let away = car.rot * out.normalize_or(Vec3::Y);
        let turns = Vec3::Y.cross(out.normalize_or(Vec3::X)) * 2.5 + Vec3::X;
        Self {
            corners,
            body: Body {
                vel: (car.vel + car.ang.cross(at - car.pos)) * 0.85 + away * 1.8 + Vec3::Y * 1.2,
                ang: car.ang + car.rot * turns,
                still: 0.0,
            },
        }
    }

    /// The same, thrown this much faster, m/s.
    pub fn hurled(mut self, faster: Vec3) -> Self {
        self.body.vel += faster;
        self
    }
}

/// Yours and the others.
#[derive(SystemParam)]
pub struct AllCars<'w> {
    drive: Res<'w, Drive>,
    others: Res<'w, Others>,
}

impl AllCars<'_> {
    pub fn yours(&self) -> &Drive {
        &self.drive
    }

    /// See [`Battered::who`].
    pub fn car(&self, who: Option<usize>) -> (&Car, &Wreck) {
        let others = &self.others.0;
        who.map_or((&self.drive.car, &self.drive.wreck), |who| {
            (&others.others[who].car, &others.wrecks[who])
        })
    }
}

type BumperParts<'a> = (
    &'a Bumper,
    &'a mut Transform,
    &'a mut Visibility,
    &'a Mesh3d,
    &'a MeshMaterial3d<CarMaterial>,
);

/// When a crash is watched again, what fell off in it is back on the car.
pub fn rewind(mut commands: Commands, tape: Res<Tape>, mut fallen: ResMut<Fallen>) {
    if tape.rewound {
        for bumper in fallen.all.iter_mut().filter_map(Option::take) {
            commands.entity(bumper).despawn();
        }
    }
}

/// Lets the bumpers of battered cars hang and fall.
pub fn hang(
    mut leaving: Leaving,
    time: Res<Time>,
    all: AllCars,
    mut cars: Query<(&mut Battered, &Transform, &Children)>,
    mut bumpers: Query<BumperParts, Without<Battered>>,
    mut sparks: ResMut<Sparks>,
) {
    for (mut hurt, pose, children) in &mut cars {
        let (car, wreck) = all.car(hurt.who);
        for &child in children {
            let Ok((bumper, mut at, mut visible, mesh, material)) = bumpers.get_mut(child) else {
                continue;
            };
            let end = bumper.0;
            let taken = hurt.ends[end];
            // Where its part of the car is now; the graphics card bends it round that (`look/bend.rs`).
            let place = bumper.1 + wreck.folded_at(bumper.1);
            visible.set_if_neq(if taken < FALLS {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
            if taken < HANGS {
                at.set_if_neq(Transform::from_translation(place));
            } else if taken < FALLS {
                // One end holds, the other swings just above the road.
                let shake = (time.elapsed_secs() * 31.0).sin() * (car.speed() / 40.0).min(1.0);
                let turn = Quat::from_rotation_z(hurt.side * (-0.17 + 0.03 * shake));
                let holds = Vec3::X * -hurt.side * 0.8;
                *at = Transform::from_translation(place + holds - turn * holds).with_rotation(turn);
                // Its low end drags every now and then.
                if car.speed() > 5.0 && shake > 0.1 {
                    let end = *pose * at.transform_point(Vec3::X * hurt.side * 0.8);
                    let floor = car.wheels[0].contact.y;
                    let count = car.speed() * 4.0 * time.delta_secs();
                    sparks.throw(end.with_y(floor + 0.03), car.vel, floor, count);
                }
            } else if !hurt.dropped[end] {
                hurt.dropped[end] = true;
                let from = *pose * at.with_translation(place);
                let loose = Loose::off(car, pose, from, (end, hurt.side));
                leaving.leave(end, wreck, (loose, from, mesh.clone(), material.clone()));
            }
        }
    }
}

/// Where a loose bumper touches the road, around its middle: it wraps round the car's corners, and
/// its ends reach `back` from there.
fn corners(back: f32) -> [Vec3; 5] {
    [
        Vec3::new(-0.87, 0.0, back),
        Vec3::new(0.87, 0.0, back),
        Vec3::new(-0.6, 0.0, 0.0),
        Vec3::new(0.6, 0.0, 0.0),
        Vec3::ZERO,
    ]
}

fn shape(corners: &[Vec3]) -> Shape<'_> {
    Shape {
        corners,
        thick: 0.045,
        inertia: 0.22,
        air: 0.0,
        spins: 25.0,
    }
}

pub fn tumble(
    mut commands: Commands,
    time: Res<Time>,
    drive: Res<Drive>,
    road: Res<TheRoad>,
    mut fallen: ResMut<Fallen>,
    mut loose: Query<(Entity, &mut Loose, &mut Transform)>,
    mut sparks: ResMut<Sparks>,
) {
    for (entity, mut loose, mut at) in &mut loose {
        let from = at.translation - drive.car.pos;
        if from.length_squared() > 350.0 * 350.0 {
            for place in &mut fallen.all {
                place.take_if(|e| *e == entity);
            }
            commands.entity(entity).despawn();
            continue;
        }
        // Drive into one and it flies.
        let local = drive.car.rot.inverse() * from;
        let corners = loose.corners;
        let shape = shape(&corners);
        let body = &mut loose.body;
        let v = drive.car.vel - body.vel;
        if local.x.abs() < 1.3 && local.z.abs() < 2.3 && v.dot(from) > 6.0 {
            body.still = 0.0;
            body.vel += v * 0.9 + Vec3::Y * 2.0;
            body.ang += v.cross(Vec3::Y) * -0.4;
        }
        if body.rests() {
            continue;
        }
        body.pass(&mut at, &shape, &*road, time.delta_secs());
        let floor = road.at(at.translation.x, at.translation.z).height;
        if at.translation.y < floor + 0.25 && body.vel.length() > 4.0 {
            let count = body.vel.length() * 4.0 * time.delta_secs();
            sparks.throw(at.translation.with_y(floor + 0.03), body.vel, floor, count);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tumble::Flat;

    #[test]
    fn a_bumper_tumbles_and_comes_to_rest() {
        let mut body = Body {
            vel: Vec3::new(2.0, 2.2, -20.0),
            ang: Vec3::new(3.0, 1.5, 2.5),
            still: 0.0,
        };
        let mut at = Transform::from_xyz(0.0, 0.43, 0.0);
        let (mut time, mut highest) = (0.0, 0.0f32);
        while !body.rests() {
            body.pass(&mut at, &shape(&corners(0.35)), &Flat, 1.0 / 120.0);
            time += 1.0 / 120.0;
            highest = highest.max(at.translation.y);
            assert!(time < 15.0, "still moving: {} {}", body.vel, body.ang);
        }
        println!(
            "at rest after {time:.1} s, {:.0} m on, highest {highest:.1} m",
            -at.translation.z
        );
        assert!(highest < 2.5 && at.translation.y > -0.1);
        assert!((10.0..80.0).contains(&-at.translation.z));
    }
}
