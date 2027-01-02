//! What stands in for more: a whole car as one mesh, the shade under it, the light before it.

use super::{
    FRONT, HALF_BASE,
    coupe::{BUMPERS, Shapes},
    paint::{CREAM, PAINTS},
    shape::Shape,
    skin::ring,
};
use crate::glow;
use bevy::prelude::*;
use car::WHEEL_RADIUS;
use std::f32::consts::{PI, TAU};

/// How coarse the others are far away, metres.
const FAR: f32 = 0.15;

/// A car as one mesh, for far away: its colours are in the mesh. One in each of the others' paints, as only
/// that differs.
pub fn in_each_paint(shapes: &Shapes, wheel: &(Shape, Shape)) -> impl Iterator<Item = Mesh> {
    let (all, painted) = joined(shapes, wheel, FAR);
    PAINTS[1..].iter().map(move |&(r, g, b)| {
        let paint = Color::srgb(r, g, b).to_linear();
        let mut one = all.clone();
        for c in &mut one.colours[..painted] {
            *c = [c[0] * paint.red, c[1] * paint.green, c[2] * paint.blue, 1.0];
        }
        one.mesh()
    })
}

/// What casts a car's shadow, so that the rest of it is drawn only once a frame. It lies a little
/// under the skin, or it would throw its corners' shadows on that.
pub fn shadow(shapes: &Shapes, wheel: &(Shape, Shape)) -> Shape {
    const COARSE: f32 = 0.08;
    const UNDER: f32 = 0.03;
    let solid = Shapes {
        paint: shapes.paint.clone(),
        matte: shapes.matte.clone(),
        cream: shapes.cream.clone(),
        bumpers: shapes.bumpers.clone(),
        ..default()
    };
    let (mut shape, _) = joined(&solid, wheel, COARSE);
    for (p, n) in shape.positions.iter_mut().zip(&shape.normals) {
        *p = (Vec3::from(*p) - Vec3::from(*n) * UNDER).to_array();
    }
    shape
}

/// You, some time ago: only a pale shape, lighter where it faces the sky and clearer at its sides.
pub fn ghost_mesh(shapes: &Shapes, wheel: &(Shape, Shape)) -> Mesh {
    let (mut shape, _) = joined(shapes, wheel, 0.05);
    for (colour, [_, up, _]) in shape.colours.iter_mut().zip(&shape.normals) {
        let light = 0.65 + 0.35 * up;
        *colour = [light, light, light, 0.75 - 0.35 * up.abs()];
    }
    shape.mesh()
}

/// All of it in one, and how many of its first corners are painted: these are white.
pub(super) fn joined(shapes: &Shapes, (tyre, rim): &(Shape, Shape), coarse: f32) -> (Shape, usize) {
    let mut all = Shape::default();
    let grey = |g: f32| LinearRgba::rgb(g, g, g);
    let mut join = |shape: &Shape, tint: LinearRgba, at: Transform| {
        let first = all.positions.len() as u32;
        for (p, n) in shape.positions.iter().zip(&shape.normals) {
            all.positions
                .push(at.transform_point(Vec3::from(*p)).to_array());
            all.normals.push((at.rotation * Vec3::from(*n)).to_array());
        }
        all.colours.extend(
            shape
                .colours
                .iter()
                .map(|c| [c[0] * tint.red, c[1] * tint.green, c[2] * tint.blue, 1.0]),
        );
        all.indices.extend(shape.indices.iter().map(|i| i + first));
    };
    let here = Transform::IDENTITY;
    let paint = shapes.paint.simpler(coarse);
    join(&paint, LinearRgba::WHITE, here);
    join(&shapes.chrome.simpler(coarse), grey(0.35), here);
    for (bumper, at) in shapes.bumpers.iter().zip(BUMPERS) {
        join(
            &bumper.simpler(coarse),
            grey(0.35),
            Transform::from_translation(at),
        );
    }
    join(&shapes.matte.simpler(coarse), grey(1.0), here);
    join(&shapes.cream.simpler(coarse), CREAM.to_linear(), here);
    // A window's colours say which pane it is.
    let mut glass = shapes.glass.clone();
    glass.colours.fill([1.0; 4]);
    join(&glass.simpler(coarse), grey(0.02), here);
    join(
        &shapes.tail.simpler(coarse),
        LinearRgba::rgb(0.35, 0.01, 0.01),
        here,
    );
    let [tyre, rim] = [tyre, rim].map(|shape| shape.simpler(coarse));
    for i in 0..4 {
        let x = if i % 2 == 0 { -car::TRACK } else { car::TRACK } / 2.0;
        let z = if i < 2 { -HALF_BASE } else { HALF_BASE };
        let turn = if i % 2 == 0 { PI } else { 0.0 };
        let at = Transform::from_xyz(x, WHEEL_RADIUS, z).with_rotation(Quat::from_rotation_y(turn));
        join(&tyre, grey(1.0), at);
        join(&rim, grey(0.3), at);
    }
    (all, paint.positions.len())
}

/// Where the tyres meet the road no light gets in at all: without that a car seems to float.
fn touches(shape: &mut Shape) {
    const RINGS: usize = 6;
    for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let middle = Vec3::new(x * 0.82, 0.004, z * HALF_BASE);
        let first = shape.positions.len();
        shape.grid(RINGS, 25, Vec3::NEG_Y, |r, c| {
            let (sin, cos) = (TAU * c as f32 / 24.0).sin_cos();
            middle + Vec3::new(cos * 0.26, 0.0, sin * 0.40) * r as f32 / (RINGS - 1) as f32
        });
        for (i, colour) in shape.colours[first..].iter_mut().enumerate() {
            let k = (i / 25) as f32 / (RINGS - 1) as f32;
            *colour = [0.0, 0.0, 0.0, 0.95 * (1.0 - k * k).powi(2)];
        }
    }
}

pub fn shade_mesh() -> Mesh {
    let mut shape = Shape::default();
    touches(&mut shape);
    let first = shape.positions.len();
    const RINGS: usize = 10;
    let at = |r: usize, c: usize| {
        let k = r as f32 / (RINGS - 1) as f32;
        let edge = ring(8.0 * c as f32 / 48.0, -2.35, 2.35, 1.20, 4.0);
        Vec3::new(edge.x * k, 0.0, edge.y * k)
    };
    shape.grid(RINGS, 49, Vec3::NEG_Y, at);
    for (i, colour) in shape.colours[first..].iter_mut().enumerate() {
        let k = (i / 49) as f32 / (RINGS - 1) as f32;
        let fade = 1.0 - ((k - 0.62) / 0.38).max(0.0);
        *colour = [0.0, 0.0, 0.0, 0.90 * fade * fade * (3.0 - 2.0 * fade)];
    }
    shape.mesh()
}

/// Two pools of light that run together, from just before the bumper to 24 m ahead.
pub fn beam_mesh() -> Mesh {
    const LONG: usize = 16;
    const WIDE: usize = 17;
    let mut shape = Shape::default();
    let spot = |r: usize, c: usize| {
        let far = (r as f32 / (LONG - 1) as f32).powf(1.5);
        let side = c as f32 / (WIDE - 1) as f32 * 2.0 - 1.0;
        (far, side)
    };
    shape.grid(LONG, WIDE, Vec3::NEG_Y, |r, c| {
        let (far, side) = spot(r, c);
        Vec3::new(side * (1.3 + 3.2 * far), 0.05, -2.3 - 22.0 * far)
    });
    for (i, colour) in shape.colours.iter_mut().enumerate() {
        let (far, side) = spot(i / WIDE, i % WIDE);
        let across = (1.0 - side * side).powi(2);
        let along = (far * 9.0).min(1.0) * (1.0 - far).powi(2);
        let k = across * along;
        *colour = [k, k, k, 1.0];
    }
    // A halo before each lamp, for whoever comes the other way.
    for x in [-0.59, 0.59] {
        let first = shape.positions.len();
        let middle = Vec3::new(x, 0.605, FRONT - 0.12);
        shape.grid(7, 17, middle + Vec3::Z, |r, c| {
            let (sin, cos) = (TAU * c as f32 / 16.0).sin_cos();
            middle + Vec3::new(cos, sin, 0.0) * 0.10 * r as f32
        });
        for (i, colour) in shape.colours[first..].iter_mut().enumerate() {
            let k = 9.0 * (1.0 - (i / 17) as f32 / 6.0).powi(3);
            *colour = [k, k, k, 1.0];
        }
    }
    glow::shape(shape.positions, shape.colours, shape.indices)
}
