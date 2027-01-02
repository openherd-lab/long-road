//! Surfaces made in code, collected into meshes.

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    platform::collections::HashMap,
    prelude::*,
};
use std::f32::consts::{PI, TAU};

pub fn hex(c: u32) -> LinearRgba {
    Color::srgb_u8((c >> 16) as u8, (c >> 8) as u8, c as u8).to_linear()
}

/// What a part of `Paints::matte` is made of goes with its colour: `s.colour = rubber(0x101011)`.
/// `look/stuff.wesl` says what that looks like. With `hex` it's smooth and dull.
pub fn rubber(c: u32) -> LinearRgba {
    made_of(1.0, c)
}
/// Woven: seats, a headliner, a carpet.
pub fn cloth(c: u32) -> LinearRgba {
    made_of(2.0, c)
}
/// Grained: a dashboard, a handle, a seal round a window.
pub fn plastic(c: u32) -> LinearRgba {
    made_of(3.0, c)
}
/// Creased, with a soft sheen: seats, door panels.
pub fn leather(c: u32) -> LinearRgba {
    made_of(4.0, c)
}
/// A short pile: the floor.
pub fn carpet(c: u32) -> LinearRgba {
    made_of(5.0, c)
}
/// Brushed, duller than chrome: pedals, a crank, a dial's ring. Its colour is that of the metal.
pub fn steel(c: u32) -> LinearRgba {
    made_of(6.0, c)
}

/// Alpha says how open to the light a corner is, 0 to 1, and two more for each stuff.
fn made_of(stuff: f32, c: u32) -> LinearRgba {
    hex(c).with_alpha(1.0 + 2.0 * stuff)
}

/// 1 inside, falling to 0 at the ends of -1..1: how a panel rounds off. A higher `n` is boxier.
pub fn round(u: f32, n: f32) -> f32 {
    (1.0 - u.abs().min(1.0).powf(n)).max(0.0).powf(1.0 / n)
}

/// Collects surfaces into one mesh, so that each material is one draw call.
#[derive(Clone)]
pub struct Shape {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub colours: Vec<[f32; 4]>,
    /// Where each corner is on the picture, for a car that its maker painted; else empty.
    pub places: Vec<[f32; 2]>,
    pub indices: Vec<u32>,
    pub colour: LinearRgba,
}

impl Default for Shape {
    fn default() -> Self {
        Self {
            positions: vec![],
            normals: vec![],
            colours: vec![],
            places: vec![],
            indices: vec![],
            colour: LinearRgba::WHITE,
        }
    }
}

impl Shape {
    /// The same with fewer triangles: corners within `size` metres that face much the same way
    /// become one. Your own car keeps all of its own.
    pub fn simpler(&self, size: f32) -> Shape {
        let mut kept: HashMap<[i32; 4], (u32, f32)> = HashMap::default();
        let mut simple = Shape {
            colour: self.colour,
            ..default()
        };
        let mut to = Vec::with_capacity(self.positions.len());
        for ((p, n), c) in self.positions.iter().zip(&self.normals).zip(&self.colours) {
            let cell = p.map(|v| (v / size).round() as i32);
            // Which of six ways it faces, so that edges stay edges.
            let axis = (0..3)
                .max_by(|&a, &b| n[a].abs().total_cmp(&n[b].abs()))
                .unwrap();
            let face = axis as i32 * 2 + i32::from(n[axis] > 0.0);
            // Nor does one stuff run into another: see `made_of`.
            let stuff = ((c[3] - 1e-3) / 2.0).max(0.0) as i32;
            let next = simple.positions.len() as u32;
            let (at, count) = kept
                .entry([cell[0], cell[1], cell[2], face + 6 * stuff])
                .or_insert((next, 0.0));
            let i = *at as usize;
            if *at == next {
                simple.positions.push(*p);
                simple.normals.push(*n);
                simple.colours.push(*c);
            } else {
                // The middle of all that fall together.
                for k in 0..3 {
                    simple.positions[i][k] += (p[k] - simple.positions[i][k]) / (*count + 1.0);
                    simple.normals[i][k] += n[k];
                }
            }
            *count += 1.0;
            to.push(*at);
        }
        for n in &mut simple.normals {
            *n = Vec3::from(*n).normalize_or(Vec3::Y).to_array();
        }
        for &[a, b, c] in self.indices.as_chunks::<3>().0 {
            let [a, b, c] = [a, b, c].map(|i| to[i as usize]);
            if a != b && b != c && a != c {
                simple.indices.extend([a, b, c]);
            }
        }
        simple
    }

    pub fn mesh(mut self) -> Mesh {
        // A car that hasn't got this part: one triangle with no size, as a mesh can't be empty.
        if self.indices.is_empty() {
            self.vertex(Vec3::ZERO, Vec3::Y);
            self.indices = vec![0; 3];
        }
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            // Kept at hand too, for the dents.
            RenderAssetUsages::default(),
        );
        if !self.places.is_empty() {
            self.places.resize(self.positions.len(), [0.0; 2]);
            mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, self.places);
        }
        mesh.with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colours)
            .with_inserted_indices(Indices::U32(self.indices))
    }

    /// Adds all of another one.
    pub fn join(&mut self, other: &Shape) {
        let first = self.positions.len() as u32;
        if !(self.places.is_empty() && other.places.is_empty()) {
            self.places.resize(self.positions.len(), [0.0; 2]);
            self.places.extend(&other.places);
            let all = self.positions.len() + other.positions.len();
            self.places.resize(all, [0.0; 2]);
        }
        self.positions.extend(&other.positions);
        self.normals.extend(&other.normals);
        self.colours.extend(&other.colours);
        self.indices.extend(other.indices.iter().map(|i| i + first));
    }

    /// Adds sheet metal, in the colour set now.
    pub fn sheet(&mut self, sheet: &coach::Sheet) {
        let first = self.positions.len() as u32;
        self.positions
            .extend(sheet.positions.iter().map(|p| p.to_array()));
        self.normals
            .extend(sheet.normals.iter().map(|n| n.to_array()));
        let [r, g, b, stuff] = self.colour.to_f32_array();
        // `look/bent_car.wesl` darkens it.
        self.colours
            .extend(sheet.open.iter().map(|&open| [r, g, b, stuff - 1.0 + open]));
        self.indices.extend(sheet.indices.iter().map(|i| i + first));
    }

    /// The same on the other side of the car.
    pub fn mirrored(&self) -> Shape {
        let mut other = self.clone();
        for v in other.positions.iter_mut().chain(&mut other.normals) {
            v[0] = -v[0];
        }
        for triangle in other.indices.as_chunks_mut::<3>().0 {
            triangle.swap(1, 2);
        }
        other
    }

    /// Marks all corners since `first` as one window, for `look/glass.wesl`: where its middle is
    /// along the car or across it, how high, 1 for a side window, and which end or side it's on.
    pub fn pane(&mut self, first: usize) {
        let (mut low, mut high) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
        for p in &self.positions[first..] {
            low = low.min(Vec3::from(*p));
            high = high.max(Vec3::from(*p));
        }
        let (middle, size) = ((low + high) * 0.5, high - low);
        let side = size.z > size.x;
        let pane = if side {
            [middle.z, middle.y, 1.0, middle.x.signum()]
        } else {
            [middle.x, middle.y, 0.0, middle.z.signum()]
        };
        self.colours[first..].fill(pane);
    }

    /// A smooth sheet. It faces away from `inside`.
    pub fn grid(
        &mut self,
        rows: usize,
        cols: usize,
        inside: Vec3,
        at: impl Fn(usize, usize) -> Vec3,
    ) {
        let points: Vec<Vec3> = (0..rows * cols).map(|i| at(i / cols, i % cols)).collect();
        let p = |r: usize, c: usize| points[r * cols + c];
        // Each corner's normal is the sum of those of the triangles round it, the larger the more.
        let mut normals = vec![Vec3::ZERO; points.len()];
        let mut faces = Vec::new();
        for r in 0..rows - 1 {
            for c in 0..cols - 1 {
                let i = r * cols + c;
                for [a, b, d] in [[i, i + 1, i + cols], [i + 1, i + cols + 1, i + cols]] {
                    let normal = (points[b] - points[a]).cross(points[d] - points[a]);
                    if normal.length() < 1e-9 {
                        continue;
                    }
                    for v in [a, b, d] {
                        normals[v] += normal;
                    }
                    faces.push([a, b, d]);
                }
            }
        }
        // Where a sheet closes on itself or at a point, the corners that meet share a normal.
        for r in 0..rows {
            if p(r, 0).distance(p(r, cols - 1)) < 1e-4 {
                let sum = normals[r * cols] + normals[r * cols + cols - 1];
                (normals[r * cols], normals[r * cols + cols - 1]) = (sum, sum);
            }
        }
        for c in [0, cols - 1] {
            if p(0, c).distance(p(rows - 1, c)) < 1e-4 {
                let sum: Vec3 = (0..rows).map(|r| normals[r * cols + c]).sum();
                (0..rows).for_each(|r| normals[r * cols + c] = sum);
            }
        }
        for r in [0, rows - 1] {
            if (1..cols).all(|c| p(r, 0).distance(p(r, c)) < 1e-4) {
                let sum: Vec3 = (0..cols).map(|c| normals[r * cols + c]).sum();
                (0..cols).for_each(|c| normals[r * cols + c] = sum);
            }
        }
        let outward: f32 = points
            .iter()
            .zip(&normals)
            .map(|(p, n)| (p - inside).dot(*n))
            .sum();
        let sign = outward.signum();
        let base = self.positions.len() as u32;
        for (point, normal) in points.iter().zip(normals) {
            self.vertex(*point, normal.normalize_or(Vec3::Y) * sign);
        }
        for [a, b, d] in faces {
            let [a, b, d] = [a, b, d].map(|v| v as u32 + base);
            self.indices
                .extend(if sign > 0.0 { [a, b, d] } else { [a, d, b] });
        }
    }

    pub fn vertex(&mut self, at: Vec3, normal: Vec3) {
        self.positions.push(at.to_array());
        self.normals.push(normal.to_array());
        self.colours.push(self.colour.to_f32_array());
    }

    /// A round bar along a path.
    pub fn tube(&mut self, path: &[Vec3], radius: f32, sides: usize) {
        self.bar(path, sides, |_| Vec2::splat(radius));
    }

    /// A flat bar, standing up: half as tall as `tall`, half as thick as `thick`.
    pub fn ribbon(&mut self, path: &[Vec3], tall: f32, thick: f32) {
        let last = (path.len() - 1) as f32;
        self.bar(path, 14, |i| {
            // Rounded at both ends.
            let k = round(i as f32 / last * 2.0 - 1.0, 12.0).max(0.05);
            Vec2::new(thick * k, tall * k)
        });
    }

    pub fn bar(&mut self, path: &[Vec3], sides: usize, size: impl Fn(usize) -> Vec2) {
        let last = path.len() - 1;
        let base = self.positions.len() as u32;
        for (i, at) in path.iter().enumerate() {
            let ahead = (path[(i + 1).min(last)] - path[i.saturating_sub(1)]).normalize_or(Vec3::Z);
            let up = if ahead.y.abs() > 0.9 {
                Vec3::Z
            } else {
                Vec3::Y
            };
            let side = ahead.cross(up).normalize();
            let up = side.cross(ahead);
            let size = size(i);
            for k in 0..sides {
                let (sin, cos) = (TAU * k as f32 / sides as f32).sin_cos();
                let out = side * cos * size.x + up * sin * size.y;
                let normal = side * cos * size.y + up * sin * size.x;
                self.vertex(at + out, normal.normalize());
            }
        }
        let n = sides as u32;
        for i in 0..last as u32 {
            for k in 0..n {
                let (a, b) = (base + i * n + k, base + i * n + (k + 1) % n);
                self.indices.extend([a, a + n, b, b, a + n, b + n]);
            }
        }
    }

    /// Turned about the X axis: `(x, radius)` along the profile.
    pub fn lathe(&mut self, profile: &[(f32, f32)], sides: usize) {
        // Faces away from the hub, which for a disc on the right side is to the right.
        self.grid(profile.len(), sides + 1, Vec3::ZERO, |r, c| {
            let (sin, cos) = (TAU * c as f32 / sides as f32).sin_cos();
            Vec3::new(profile[r].0, profile[r].1 * cos, profile[r].1 * sin)
        });
    }

    pub fn ellipsoid(&mut self, centre: Vec3, size: Vec3) {
        self.grid(11, 21, centre, |r, c| {
            let (y, flat) = (PI * r as f32 / 10.0).sin_cos();
            let (sin, cos) = (TAU * (c % 20) as f32 / 20.0).sin_cos();
            centre + Vec3::new(y * cos, flat, y * sin) * size
        });
    }

    pub fn cuboid(&mut self, centre: Vec3, size: Vec3) {
        for axis in 0..3 {
            for side in [-0.5, 0.5] {
                self.grid(2, 2, centre, |r, c| {
                    let (a, b) = (r as f32 - 0.5, c as f32 - 0.5);
                    let unit = match axis {
                        0 => Vec3::new(side, a, b),
                        1 => Vec3::new(a, side, b),
                        _ => Vec3::new(a, b, side),
                    };
                    centre + unit * size
                });
            }
        }
    }
}
