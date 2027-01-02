//! The car you see: a small two-door coupe, made in code. No real make.
//!
//! Its origin is on the ground, midway between the axles, and it faces -Z.

mod bays;
mod cabin;
mod camper;
mod coupe;
mod doors;
mod ends;
mod hazard;
mod howl;
mod ironvale;
mod lids;
mod mirror;
mod model;
mod nose;
mod outside;
mod packed;
mod paint;
mod panels;
mod parts;
pub mod seat;
mod set;
pub mod shape;
mod simple;
mod skin;
#[cfg(test)]
mod tests;
mod under;

pub use coupe::BUMPERS;
#[cfg(test)]
pub use model::{Which, which};
pub use model::{empty as from_artist, make, pipes, racer};
pub use panels::{BONNET, DOORS, PANELS, corners, hinge};
pub use parts::{OtherDriver, OtherLamp, OtherWheel, Parts, kind};
pub use seat::{OURS, Seat, seat};
pub use shape::{Shape, hex, round};
pub use skin::headlight;

use self::paint::Paints;
use crate::{
    dents::{Battered, Lamp, Metal, hang_panels},
    drive::{Drive, DriveSet},
    glow::Glow,
    look::{Bends, CarMaterial, GlassMaterial, photo},
};
use bevy::{light::NotShadowCaster, prelude::*};

const HALF_BASE: f32 = 1.275;

const FRONT: f32 = -2.05;
const REAR: f32 = 2.15;
const MID: f32 = (FRONT + REAR) / 2.0;
const HALF_LENGTH: f32 = (REAR - FRONT) / 2.0;
const HALF_WIDTH: f32 = 0.85;
const ARCH: f32 = 0.365;

pub struct CarBodyPlugin;

impl Plugin for CarBodyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn).add_systems(
            Update,
            (
                place,
                shade,
                light_up,
                hazard::blink,
                seat::handle,
                seat::sit,
            )
                .after(DriveSet),
        );
    }
}

#[derive(Component)]
pub struct Body;

/// Front left, front right, rear left, rear right.
#[derive(Component)]
pub struct WheelOf(pub usize);

fn place(
    (drive, parts): (Res<Drive>, Res<Parts>),
    mut body: Single<&mut Transform, (With<Body>, Without<WheelOf>)>,
    mut wheels: Query<(&WheelOf, &mut Transform), Without<Body>>,
) {
    **body = drive.pose();
    let back = drive.lean().inverse();
    for (which, mut transform) in &mut wheels {
        let wheel = drive.car.wheels[which.0];
        transform.translation = back * parts.stance.place(wheel.centre);
        transform.rotation =
            back * Quat::from_rotation_y(-wheel.steer) * Quat::from_rotation_x(-wheel.angle);
    }
}

/// The rear window on the left of your car. Moving it down opens it: see dog.rs.
#[derive(Component)]
pub struct Quarter;

/// The darkness under a car, where the sky's light doesn't reach. Without it the car floats.
#[derive(Component)]
struct Shade;

fn shade(drive: Res<Drive>, mut shade: Single<(&mut Transform, &mut Visibility), With<Shade>>) {
    let car = &drive.car;
    let grounded = car.wheels.iter().all(|w| w.load > 0.0);
    shade.1.set_if_neq(if grounded {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
    // It lies on the road, however the body leans.
    let [a, b, c, d] = car.wheels.map(|w| w.contact);
    let (ahead, right) = ((a + b - c - d).normalize_or(Vec3::NEG_Z), (b + d - a - c));
    let up = right.cross(ahead).normalize_or(Vec3::Y);
    let pose = drive.pose();
    // The contacts are a step old at most; where the car is comes from its smooth pose.
    let height = (a + b + c + d).dot(up) / 4.0;
    let under = pose.translation + up * (height - pose.translation.dot(up) + 0.02);
    *shade.0 = Transform::from_translation(under).looking_to(ahead, up);
}

fn light_up(
    drive: Res<Drive>,
    parts: Res<Parts>,
    mut lamps: Query<(&TailLamp, &mut MeshMaterial3d<CarMaterial>)>,
    mut lit: Local<Option<bool>>,
) {
    let braking = drive.car.brake > 0.05;
    if *lit == Some(braking) {
        return;
    }
    *lit = Some(braking);
    for (lamp, mut material) in &mut lamps {
        material.0 = parts.lamp(lamp.0, braking);
    }
}

/// On your own car's tail lamps: 0 the glass, 1 the bulbs.
#[derive(Component)]
struct TailLamp(usize);

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<CarMaterial>>,
    mut glasses: ResMut<Assets<GlassMaterial>>,
    mut plain: ResMut<Assets<StandardMaterial>>,
    mut glows: ResMut<Assets<Glow>>,
    (mut images, bends): (ResMut<Assets<Image>>, Res<Bends>),
) {
    let sheets = model::sheets().map(|[colour, rest]| {
        [(colour, true), (rest, false)].map(|(webp, srgb)| images.add(photo::sheet(webp, srgb)))
    });
    let paints = Paints::new(&mut materials, &mut glasses, sheets, &bends);
    let mut parts = Parts::new(
        paints,
        &mut meshes,
        &mut materials,
        &mut plain,
        &mut glows,
        &bends,
    );
    let glow = materials.add(bends.on(seat::glowing()));
    commands
        .spawn((
            Body,
            Battered::default(),
            Name::new("car"),
            Transform::default(),
            Visibility::default(),
        ))
        .with_children(|car| {
            parts
                .yours
                .body(car, (&parts.paints.yours[0], &parts.paints.amber), true);
            for i in 0..2 {
                car.spawn((
                    TailLamp(i),
                    Lamp,
                    Metal,
                    NotShadowCaster,
                    Mesh3d(parts.yours.tail[i].clone()),
                    MeshMaterial3d(parts.lamp(i, false)),
                ));
            }
            car.spawn((Quarter, parts.quarter()));
            hang_panels(car, &parts);
            // Nobody sits in the CarConcept yet.
            if !from_artist() {
                seat::furnish(car, &mut parts, glow, &mut meshes);
            }
            for i in 0..4 {
                car.spawn((WheelOf(i), Transform::default(), Visibility::default()))
                    .with_children(|wheel| parts.yours.wheel(wheel, i));
            }
        });
    commands.spawn((Shade, parts.shade()));
    commands.insert_resource(parts);
}
