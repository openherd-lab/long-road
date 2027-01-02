//! Wheels that came off. The physics says when (`crates/car/src/bent.rs`); here the wheel goes on
//! alone, rolling for as long as it has speed, and the car throws sparks where it scrapes.

use super::{Battered, bumpers::AllCars};
use crate::{
    car_body::{OtherWheel, WheelOf},
    look::CarMaterial,
    replay::Tape,
    sparks::Sparks,
    tumble::{Body, Shape},
    world::TheRoad,
};
use bevy::prelude::*;
use car::{Car, Ground, WHEEL_RADIUS};
use std::{collections::VecDeque, f32::consts::TAU};

/// So many lie about; then the first goes.
const MOST: usize = 8;
/// Farther away than this they're gone, metres.
const FAR: f32 = 350.0;
/// Half as wide as a tyre, where it touches the ground.
const HALF_WIDE: f32 = 0.09;
/// What the tyre's own thickness adds.
const THICK: f32 = 0.03;

/// The wheels on their own, the oldest first.
#[derive(Resource, Default)]
pub struct Rolling(VecDeque<Entity>);

#[derive(Component)]
pub struct Runaway(Body);

impl Runaway {
    /// Wheel `i` leaves `car` from `at`: as fast as the car goes, rolling, and a little outwards.
    fn off(car: &Car, i: usize, at: Vec3) -> Self {
        let side = if i.is_multiple_of(2) { -1.0 } else { 1.0 };
        let out = car.rot * Vec3::X * side;
        let vel = car.vel + car.ang.cross(at - car.pos) + out * 1.6 + Vec3::Y * 1.4;
        Self(Body {
            vel,
            ang: Vec3::Y.cross(car.vel) / WHEEL_RADIUS + car.forward() * side * 0.5,
            still: 0.0,
        })
    }
}

/// Where a wheel turned like this can touch the ground: at the lowest place of each of its edges, and
/// a third of the way round to both sides, for when it lies flat.
fn corners(turned: Quat) -> [Vec3; 6] {
    let down = turned.inverse() * Vec3::NEG_Y;
    let lowest = down.z.atan2(down.y);
    std::array::from_fn(|i| {
        let (sin, cos) = (lowest + TAU / 3.0 * (i / 2) as f32).sin_cos();
        let side = if i.is_multiple_of(2) { -1.0 } else { 1.0 };
        let r = WHEEL_RADIUS - THICK;
        Vec3::new(HALF_WIDE * side, cos * r, sin * r)
    })
}

/// A moment of `dt` seconds on its way.
fn go(body: &mut Body, at: &mut Transform, ground: &impl Ground, dt: f32) {
    let steps = (dt.min(0.1) * 120.0).ceil().max(1.0);
    let dt = dt.min(0.1) / steps;
    for _ in 0..steps as usize {
        // Too slow to stay up, it leans over to the side it leans to.
        let axle = at.rotation * Vec3::X;
        let slow = (1.0 - body.vel.length() / 3.0).clamp(0.0, 1.0);
        if axle.y.abs() < 0.9 && !body.rests() {
            let ahead = axle.cross(Vec3::Y).normalize_or(Vec3::Z);
            let over = if axle.y < 0.0 { -1.0 } else { 1.0 };
            body.ang += ahead * over * slow * 20.0 * dt;
        }
        body.pass(at, &shape(&corners(at.rotation)), ground, dt);
    }
}

fn shape(corners: &[Vec3]) -> Shape<'_> {
    Shape {
        corners,
        thick: THICK,
        // Most of it is in the tyre.
        inertia: WHEEL_RADIUS * WHEEL_RADIUS * 0.7,
        air: 0.002,
        spins: 90.0,
    }
}

type OnACar<'a> = (
    Option<&'a WheelOf>,
    Option<&'a OtherWheel>,
    &'a Transform,
    &'a mut Visibility,
    &'a Children,
);
type Pieces<'a> = (&'a Mesh3d, &'a MeshMaterial3d<CarMaterial>, &'a Transform);

/// Takes lost wheels off their cars and sends them on their way. A whole car has them all again.
pub fn part(
    mut commands: Commands,
    (all, tape): (AllCars, Res<Tape>),
    mut rolling: ResMut<Rolling>,
    mut cars: Query<(&mut Battered, &Transform, &Children)>,
    mut wheels: Query<OnACar, Without<Battered>>,
    pieces: Query<Pieces, (Without<Battered>, Without<WheelOf>, Without<OtherWheel>)>,
) {
    for (mut hurt, pose, children) in &mut cars {
        let (car, _) = all.car(hurt.who);
        let lost = car.bent.lost;
        // A new life has new wheels, and the old one's may be hidden still.
        if hurt.bare == Some(lost) {
            continue;
        }
        hurt.bare = Some(lost);
        // What was gone before a crash that's watched again isn't lost once more.
        if tape.rewound {
            hurt.gone = lost;
        }
        for &child in children {
            let Ok((yours, theirs, at, mut visible, made_of)) = wheels.get_mut(child) else {
                continue;
            };
            let Some(i) = yours.map(|w| w.0).or(theirs.map(|w| w.0)) else {
                continue;
            };
            visible.set_if_neq(if lost[i] {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            });
            if !lost[i] || hurt.gone[i] {
                continue;
            }
            let from = *pose * *at;
            let wheel = commands
                .spawn((
                    Runaway::off(car, i, from.translation),
                    from,
                    Visibility::default(),
                ))
                .with_children(|wheel| {
                    for (mesh, material, side) in pieces.iter_many(made_of).flatten() {
                        wheel.spawn((mesh.clone(), material.clone(), *side));
                    }
                })
                .id();
            rolling.0.push_back(wheel);
            if rolling.0.len() > MOST
                && let Some(oldest) = rolling.0.pop_front()
            {
                commands.entity(oldest).despawn();
            }
        }
        hurt.gone = lost;
    }
}

/// When a crash is watched again, its wheels are back on the car.
pub fn rewind(mut commands: Commands, tape: Res<Tape>, mut rolling: ResMut<Rolling>) {
    if tape.rewound {
        for wheel in rolling.0.drain(..) {
            commands.entity(wheel).despawn();
        }
    }
}

pub fn roll(
    mut commands: Commands,
    (time, all, road): (Res<Time>, AllCars, Res<TheRoad>),
    mut rolling: ResMut<Rolling>,
    mut wheels: Query<(Entity, &mut Runaway, &mut Transform)>,
) {
    let car = all.car(None).0;
    for (entity, mut wheel, mut at) in &mut wheels {
        let from = at.translation - car.pos;
        if from.length_squared() > FAR * FAR {
            rolling.0.retain(|e| *e != entity);
            commands.entity(entity).despawn();
            continue;
        }
        let body = &mut wheel.0;
        // Drive into one and it flies.
        let (local, v) = (car.rot.inverse() * from, car.vel - body.vel);
        if body.rests() && local.x.abs() < 1.1 && local.z.abs() < 2.2 && v.dot(from) > 4.0 {
            body.still = 0.0;
            body.vel += v * 0.8 + Vec3::Y * 1.5;
            body.ang += v.cross(Vec3::Y) * -1.5;
        }
        if !body.rests() {
            go(body, &mut at, &*road, time.delta_secs());
        }
    }
}

/// A bare hub on the road throws sparks and grinds.
pub fn scrape(
    time: Res<Time>,
    all: AllCars,
    cars: Query<&Battered>,
    mut sparks: ResMut<Sparks>,
    road: Res<TheRoad>,
) {
    for hurt in &cars {
        let (car, _) = all.car(hurt.who);
        for (wheel, lost) in car.wheels.iter().zip(car.bent.lost) {
            let fast = car.vel.length();
            if !lost || wheel.load < 100.0 || fast < 2.5 {
                continue;
            }
            let hit = road.at(wheel.contact.x, wheel.contact.z);
            if hit.drag > 0.0 {
                continue;
            }
            let count = (fast * 9.0).min(200.0) * time.delta_secs();
            let at = wheel.contact.with_y(hit.height + 0.03);
            sparks.throw(at, car.vel, hit.height, count);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{drive::Drive, sound::Around, traffic::Others, tumble::Flat};
    use bevy::ecs::system::RunSystemOnce;
    use car::STEP;
    use robot::crash::Kind;

    #[test]
    fn a_wheel_rolls_on_and_falls_over() {
        for kmh in [20.0, 60.0, 110.0f32] {
            let mut car = Car::new(Vec3::ZERO, Vec3::NEG_Z, Vec3::Y);
            car.vel = Vec3::NEG_Z * kmh / 3.6;
            let mut at = Transform::from_xyz(-0.75, WHEEL_RADIUS, -1.3);
            let mut wheel = Runaway::off(&car, 0, at.translation).0;
            let (mut time, mut highest) = (0.0, 0.0f32);
            while !wheel.rests() {
                go(&mut wheel, &mut at, &Flat, 1.0 / 60.0);
                time += 1.0 / 60.0;
                highest = highest.max(at.translation.y);
                assert!(time < 40.0, "still rolling: {} {}", wheel.vel, wheel.ang);
            }
            let (far, lies) = (at.translation.length(), (at.rotation * Vec3::X).y.abs());
            println!(
                "{kmh} km/h: {far:.0} m in {time:.1} s, highest {highest:.1} m, flat {lies:.2}"
            );
            assert!(far > kmh / 3.6 && far < 300.0, "it rolls a good way");
            assert!(highest < 1.5 && at.translation.y > 0.0);
            assert!(lies > 0.9, "it lies on its side");
        }
    }

    #[test]
    fn a_corner_into_a_tree_costs_one_and_a_knock_none() {
        let road = TheRoad::default();
        let lost = |kind, faster: f32| {
            let (mut drive, mut others) = Drive::before_crash(kind, 300.0, &road).expect("a place");
            drive.car.vel *= faster;
            for _ in 0..(5.5 / STEP) as usize {
                drive.decide(&others, &road);
                drive.step(&mut others, &road);
            }
            println!(
                "{kind:?} x{faster}: {:?} at {:?}",
                drive.car.bent.lost, drive.car.pos
            );
            drive.car.bent.lost.iter().filter(|lost| **lost).count()
        };
        assert_eq!(lost(Kind::Corner, 1.0), 1);
        for kind in [Kind::Tree, Kind::Rail, Kind::Bush, Kind::Cones] {
            assert_eq!(lost(kind, 1.0), 0, "{kind:?}");
        }
    }

    /// How many of your wheels aren't drawn, after one more frame.
    fn hidden(app: &mut App) -> usize {
        app.update();
        let mut wheels = app.world_mut().query::<(&WheelOf, &Visibility)>();
        let wheels = wheels.iter(app.world());
        wheels
            .filter(|(_, seen)| **seen == Visibility::Hidden)
            .count()
    }

    /// After R, and while the crash is watched again with V.
    #[test]
    fn a_whole_car_has_all_its_wheels_again() {
        for again in [false, true] {
            let road = TheRoad::default();
            let (drive, others) =
                Drive::before_crash(Kind::Corner, 300.0, &road).expect("a place for it");
            let mut app = App::new();
            app.init_resource::<Time>()
                .init_resource::<Tape>()
                .init_resource::<Rolling>()
                .init_resource::<Sparks>()
                .init_resource::<Around>()
                .insert_resource(road)
                .insert_resource(drive)
                .insert_resource(Others(others))
                .add_systems(Update, (super::super::knocks, part).chain());
            let car = (Battered::default(), Transform::default());
            app.world_mut().spawn(car).with_children(|car| {
                for i in 0..4 {
                    car.spawn((WheelOf(i), Transform::default(), Visibility::default()))
                        .with_child(Transform::default());
                }
            });
            assert_eq!(hidden(&mut app), 0);
            type All<'w> = (ResMut<'w, Tape>, ResMut<'w, Drive>, ResMut<'w, Others>);
            let crash = |(mut tape, mut drive, mut others): All, road: Res<TheRoad>| {
                for _ in 0..(5.5 / STEP) as usize {
                    tape.step(&mut drive, &mut others.0, &road);
                }
            };
            app.world_mut().run_system_once(crash).unwrap();
            assert_eq!(hidden(&mut app), 1);
            let back = move |(mut tape, mut drive, mut others): All, road: Res<TheRoad>| {
                if again {
                    tape.rewind(&mut drive, &mut others.0);
                    assert!(tape.rewound);
                } else {
                    drive.back_to(300.0, &road);
                    tape.forget();
                }
            };
            app.world_mut().run_system_once(back).unwrap();
            assert_eq!(hidden(&mut app), 0, "watched again: {again}");
        }
    }
}
