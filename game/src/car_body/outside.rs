//! What one sees of a car from outside: for a great many of them far away, seats and the backs of
//! panels would be most of the work.

use super::{coupe::Shapes, paint::PAINTS, shape::Shape, simple::joined};
use bevy::prelude::*;
use std::f32::consts::TAU;

/// So many pixels to a metre are looked at, from so many sides, and from so high above the ground each time.
const FINE: f32 = 20.0;
const ROUND: usize = 8;
const HIGH: [f32; 2] = [0.1, 0.6];
/// Metres within which corners become one.
const COARSE: f32 = 0.3;

/// A car that stands somewhere, all of it in one, and how many of its first corners are painted.
pub struct Empty(Shape, usize);

impl Empty {
    pub fn new(shapes: &Shapes, wheel: &(Shape, Shape)) -> Self {
        let (all, painted) = joined(shapes, wheel, COARSE);
        Self(all, painted)
    }

    /// One in each of the others' paints, for far away, where there are a hundred of them. Each takes a
    /// fifth of the triangles of `Parts::whole`.
    pub fn in_each_paint(&self, meshes: &mut Assets<Mesh>) -> Vec<Handle<Mesh>> {
        let mut all = self.0.clone();
        for colour in &mut all.colours[..self.1] {
            colour[3] = 0.0;
        }
        let all = outside(&all);
        let each = PAINTS[1..].iter().map(|&(r, g, b)| {
            let paint = Color::srgb(r, g, b).to_linear();
            let mut one = all.clone();
            for c in one.colours.iter_mut().filter(|c| c[3] == 0.0) {
                *c = [c[0] * paint.red, c[1] * paint.green, c[2] * paint.blue, 1.0];
            }
            meshes.add(one.mesh())
        });
        each.collect()
    }
}

/// The same without what's hidden from every side.
fn outside(shape: &Shape) -> Shape {
    let corners: Vec<Vec3> = shape.positions.iter().map(|&p| p.into()).collect();
    let triangles = shape.indices.as_chunks::<3>().0;
    let mut seen = vec![false; triangles.len()];
    for high in HIGH {
        for i in 0..ROUND {
            let (sin, cos) = (TAU * (i as f32 + 0.5) / ROUND as f32).sin_cos();
            look(&corners, triangles, Vec3::new(cos, high, sin), &mut seen);
        }
    }
    let mut kept = Shape::default();
    let mut to = vec![None; corners.len()];
    for (triangle, _) in triangles.iter().zip(seen).filter(|(_, seen)| *seen) {
        for &i in triangle {
            let i = i as usize;
            let at = *to[i].get_or_insert_with(|| {
                kept.positions.push(shape.positions[i]);
                kept.normals.push(shape.normals[i]);
                kept.colours.push(shape.colours[i]);
                kept.positions.len() as u32 - 1
            });
            kept.indices.push(at);
        }
    }
    kept
}

/// Marks what's nearest somewhere in a picture taken from there.
fn look(corners: &[Vec3], triangles: &[[u32; 3]], from: Vec3, seen: &mut [bool]) {
    let back = from.normalize();
    let right = Vec3::Y.cross(back).normalize();
    let up = back.cross(right);
    // Across, down and towards the eye.
    let flat: Vec<Vec3> = corners
        .iter()
        .map(|p| Vec3::new(p.dot(right) * FINE, p.dot(up) * FINE, p.dot(back)))
        .collect();
    let low = flat.iter().fold(Vec3::MAX, |low, p| low.min(*p)).floor();
    let high = flat.iter().fold(Vec3::MIN, |high, p| high.max(*p)).ceil();
    let wide = (high.x - low.x) as usize + 1;
    let mut nearest = vec![(f32::MIN, usize::MAX); wide * ((high.y - low.y) as usize + 1)];
    for (which, triangle) in triangles.iter().enumerate() {
        let [a, b, c] = triangle.map(|i| flat[i as usize] - low);
        let area = (b - a).truncate().perp_dot((c - a).truncate());
        // The card leaves out what faces away, so it hides nothing.
        if area < 1e-6 {
            continue;
        }
        let (from, to) = (a.min(b).min(c).floor(), a.max(b).max(c).ceil());
        for y in from.y as usize..to.y as usize {
            for x in from.x as usize..to.x as usize {
                let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let v = (p - a.truncate()).perp_dot((c - a).truncate()) / area;
                let w = (b - a).truncate().perp_dot(p - a.truncate()) / area;
                if v < 0.0 || w < 0.0 || v + w > 1.0 {
                    continue;
                }
                let near = a.z + v * (b.z - a.z) + w * (c.z - a.z);
                let pixel = &mut nearest[y * wide + x];
                if near > pixel.0 {
                    *pixel = (near, which);
                }
            }
        }
    }
    for (_, which) in nearest {
        if which != usize::MAX {
            seen[which] = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::car_body::{camper, coupe, ends};

    /// Few enough for a hundred of them, and still as long, wide and high as the car.
    #[test]
    fn an_empty_car_far_away_is_a_light_one() {
        let wheel = ends::wheel();
        for shapes in [coupe::build(false).shut(), camper::build()] {
            let Empty(all, _) = Empty::new(&shapes, &wheel);
            let few = outside(&all);
            let triangles = few.indices.len() / 3;
            println!("{triangles} of {} triangles", all.indices.len() / 3);
            assert!((800..3000).contains(&triangles));
            let size = |shape: &Shape| {
                let all = shape.positions.iter().map(|&p| Vec3::from(p));
                all.clone().fold(Vec3::MIN, Vec3::max) - all.fold(Vec3::MAX, Vec3::min)
            };
            assert!((size(&few) - size(&all)).abs().max_element() < 0.1);
        }
    }
}
