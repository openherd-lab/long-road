//! Plain pieces with painted corners, built straight and then bent along the road.
//!
//! A piece has its own axes: x away from the road, y up, z the way one drives. All in metres.

use super::{pieces, surface::Stuff};
use bevy::{
    asset::RenderAssetUsages, mesh::Indices, platform::collections::HashMap, prelude::*,
    render::render_resource::PrimitiveTopology,
};
use road::Road;

/// Linear red, green and blue.
pub type Paint = [f32; 3];

#[derive(Default, Clone)]
pub struct Shape {
    pub places: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub paints: Vec<Paint>,
    pub stuffs: Vec<Stuff>,
    /// Where on its board a corner is. What repeats is laid on by the metre, in `put`.
    pub uvs: Vec<Vec2>,
    /// How much of the sky each corner sees, 0 to 1. Only what's put up has it.
    pub opens: Vec<f32>,
    /// Counter-clockwise, seen from outside, where x, y and z turn like a right hand's.
    pub corners: Vec<u32>,
    /// Too small to be made out in the wet road, or to be missed in a shadow: see `apart`.
    smalls: Vec<bool>,
    /// What the next faces are made of, and whether they're small.
    stuff: Stuff,
    small: bool,
}

impl Shape {
    /// What follows is made of this.
    pub fn of(&mut self, stuff: Stuff) -> &mut Self {
        self.stuff = stuff;
        self
    }

    /// What follows is small, or no longer.
    pub fn small(&mut self, small: bool) {
        self.small = small;
    }

    /// One of the eight boards, from its lower left corner round: four times as wide as it's high.
    pub fn board(&mut self, at: [Vec3; 4], number: u32, light: f32) {
        let before = self.stuff;
        self.of(Stuff::Board).face(at, [light; 3]);
        self.stuff = before;
        let (top, sheet) = ((number % 4) as f32 * 0.25, (number / 4 % 2) as f32);
        let first = self.uvs.len() - 4;
        let corners = [(0.0, 0.25), (1.0, 0.25), (1.0, 0.0), (0.0, 0.0)];
        for (uv, (u, v)) in self.uvs[first..].iter_mut().zip(corners) {
            // The second four are counted from 2 on: see `mesh`.
            *uv = Vec2::new(u + sheet * 2.0, top + v);
        }
    }

    /// Four corners, counter-clockwise from the side one sees.
    pub fn face(&mut self, at: [Vec3; 4], paint: Paint) {
        let first = self.places.len() as u32;
        let normal = (at[1] - at[0]).cross(at[3] - at[0]).normalize_or_zero();
        self.places.extend(at);
        self.normals.extend([normal; 4]);
        self.paints.extend([paint; 4]);
        self.stuffs.extend([self.stuff; 4]);
        self.smalls.extend([self.small; 4]);
        self.uvs.extend([Vec2::ZERO; 4]);
        self.corners.extend([0, 1, 2, 0, 2, 3].map(|i| first + i));
    }

    /// Seen from both sides.
    pub fn sheet(&mut self, at: [Vec3; 4], paint: Paint) {
        self.face(at, paint);
        self.face([at[3], at[2], at[1], at[0]], paint);
    }

    /// A box between two corners.
    pub fn block(&mut self, low: Vec3, high: Vec3, paint: Paint) {
        let middle = (low + high) * 0.5;
        let half = (high - low) * 0.5;
        self.beam_along(
            middle,
            [Vec3::X * half.x, Vec3::Y * half.y, Vec3::Z * half.z],
            paint,
            3,
        );
    }

    /// A straight beam from `a` to `b`, `thick` across.
    pub fn beam(&mut self, a: Vec3, b: Vec3, thick: f32, paint: Paint) {
        self.beam_or_wire(a, b, thick, paint, 3);
    }

    /// The same without its ends: for what goes on in the next piece, where nobody sees them.
    pub fn wire(&mut self, a: Vec3, b: Vec3, thick: f32, paint: Paint) {
        self.beam_or_wire(a, b, thick, paint, 2);
    }

    fn beam_or_wire(&mut self, a: Vec3, b: Vec3, thick: f32, paint: Paint, pairs: usize) {
        let way = (b - a).normalize_or_zero();
        let side = if way.y.abs() > 0.9 { Vec3::X } else { Vec3::Y };
        let across = way.cross(side).normalize_or_zero();
        let over = across.cross(way);
        let half = thick * 0.5;
        self.beam_along(
            (a + b) * 0.5,
            [across * half, over * half, (b - a) * -0.5],
            paint,
            pairs,
        );
    }

    /// A box round `middle` that reaches so far each way, or only the first two `pairs` of its faces.
    fn beam_along(&mut self, middle: Vec3, [x, y, z]: [Vec3; 3], paint: Paint, pairs: usize) {
        // Whichever way the three turn, the faces look outwards.
        let z = if x.cross(y).dot(z) < 0.0 { -z } else { z };
        for (out, a, b) in [(x, y, z), (y, z, x), (z, x, y)].into_iter().take(pairs) {
            for (out, a) in [(out, a), (-out, -a)] {
                let m = middle + out;
                self.face([m - a - b, m + a - b, m + a + b, m - a + b], paint);
            }
        }
    }

    /// Makes room for `many` more like this one.
    pub fn reserve(&mut self, piece: &Self, many: usize) {
        let more = piece.places.len() * many;
        self.places.reserve(more);
        self.normals.reserve(more);
        self.paints.reserve(more);
        self.stuffs.reserve(more);
        self.uvs.reserve(more);
        self.opens.reserve(more);
        self.smalls.reserve(more);
        self.corners.reserve(piece.corners.len() * many);
    }

    /// Puts `piece` beside the road: its z = 0 at `s`, its x = 0 as many metres to the right of the
    /// middle as `lateral` says for its z, and its x pointing away from the road. Long pieces follow
    /// the bend.
    pub fn put(
        &mut self,
        piece: &Self,
        road: &Road,
        s: f32,
        lateral: impl Fn(f32) -> f32,
        origin: Vec3,
    ) {
        let side = if lateral(0.0) < 0.0 { -1.0 } else { 1.0 };
        self.stand(piece, s, side, |z| {
            let frame = road.at(s + z);
            let right = Vec3::new(frame.right.x, 0.0, frame.right.z).normalize();
            let fwd = Vec3::new(frame.fwd.x, 0.0, frame.fwd.z).normalize();
            let mut foot = frame.pos + right * lateral(z);
            foot.y = road.height(foot.x, foot.z);
            [foot - origin, right * side, fwd]
        });
    }

    /// Puts `piece` where `foot` says for each of its z: the place of its x = 0, and which way its x and its
    /// z point. `side` is 1 where those two and up turn like a left hand's. What repeats goes on from `s`.
    pub fn stand(&mut self, piece: &Self, s: f32, side: f32, foot: impl Fn(f32) -> [Vec3; 3]) {
        let first = self.places.len() as u32;
        // Most corners have their z in common with others, and where it lies takes long to find out.
        let mut known: HashMap<u32, [Vec3; 3]> = default();
        for (at, normal) in piece.places.iter().zip(&piece.normals) {
            let [foot, out, fwd] = *known.entry(at.z.to_bits()).or_insert_with(|| foot(at.z));
            self.places.push(foot + out * at.x + Vec3::Y * at.y);
            self.normals
                .push(out * normal.x + Vec3::Y * normal.y + fwd * normal.z);
        }
        self.paints.extend(&piece.paints);
        self.stuffs.extend(&piece.stuffs);
        // A model brings none.
        let smalls = piece.smalls.iter().copied();
        self.smalls.extend(
            smalls
                .chain(std::iter::repeat(false))
                .take(piece.places.len()),
        );
        for (i, uv) in piece.uvs.iter().enumerate() {
            self.uvs.push(if piece.stuffs[i] == Stuff::Rail {
                let p = piece.places[i];
                Vec2::new(
                    (p.z + s) / pieces::LENGTH,
                    (pieces::TOP - p.y) / pieces::WAVES,
                )
            } else if piece.stuffs[i].repeats() {
                by_the_metre(piece.places[i] + Vec3::Z * s, piece.normals[i])
                    / piece.stuffs[i].metres()
            } else if side > 0.0 && piece.stuffs[i] == Stuff::Board {
                // Right of the road everything is mirrored, and words mustn't be.
                let sheet = (uv.x / 2.0).floor() * 2.0;
                Vec2::new(sheet + 1.0 - (uv.x - sheet), uv.y)
            } else {
                *uv
            });
        }
        // To the right of the road the axes turn like a left hand's.
        for corner in piece.corners.as_chunks::<3>().0 {
            let [a, b, c] = corner.map(|i| first + i);
            self.corners
                .extend(if side > 0.0 { [a, c, b] } else { [a, b, c] });
        }
    }

    pub fn triangles(&self) -> usize {
        self.corners.len() / 3
    }

    /// What's large, and what's small. No face is in both.
    pub fn apart(&self) -> [Self; 2] {
        [false, true].map(|small| {
            let mut part = Self::default();
            let mut new = vec![u32::MAX; self.places.len()];
            for (i, new) in new.iter_mut().enumerate() {
                if self.smalls[i] != small {
                    continue;
                }
                *new = part.places.len() as u32;
                part.places.push(self.places[i]);
                part.normals.push(self.normals[i]);
                part.paints.push(self.paints[i]);
                part.stuffs.push(self.stuffs[i]);
                part.uvs.push(self.uvs[i]);
                part.opens.push(self.opens[i]);
                part.smalls.push(small);
            }
            let corners = self.corners.iter().map(|&i| new[i as usize]);
            part.corners = corners.filter(|&i| i != u32::MAX).collect();
            part
        })
    }

    pub fn mesh(self) -> Mesh {
        let corners = self.paints.iter().zip(&self.stuffs).zip(&self.uvs);
        let opens = self.opens.iter().copied().chain(std::iter::repeat(1.0));
        let paints: Vec<_> = corners
            .zip(opens)
            .map(|(((&[r, g, b], &stuff), uv), open)| {
                let second = stuff == Stuff::Board && uv.x >= 2.0;
                // Which stuff, and behind the point how much sky.
                let stuff = stuff as u32 as f32 + f32::from(u8::from(second));
                [r, g, b, stuff + 0.05 + 0.9 * open]
            })
            .collect();
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.places)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, paints)
        .with_inserted_indices(Indices::U32(self.corners))
    }
}

/// Where a picture is laid on a face, in metres, by the way it looks: on a wall upright, on a roof
/// with its upright lines away from the road.
fn by_the_metre(p: Vec3, normal: Vec3) -> Vec2 {
    let n = normal.abs();
    if n.y > 0.7 {
        Vec2::new(p.z, p.x)
    } else if n.x > n.z {
        Vec2::new(p.z, -p.y)
    } else {
        Vec2::new(p.x, -p.y)
    }
}

/// 0 to 1, always the same for the same numbers.
pub fn unit(a: u32, b: u32) -> f32 {
    let mut h = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    ((h ^ (h >> 15)) >> 8) as f32 / 16_777_216.0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every face of a closed piece looks away from its middle, on both sides of the road.
    #[test]
    fn faces_look_outwards() {
        let road = Road::new(vec![road::miles::yardstick()]);
        let mut block = Shape::default();
        block.block(Vec3::new(1.0, 0.0, 2.0), Vec3::new(2.0, 3.0, 6.0), [1.0; 3]);
        block.beam(
            Vec3::new(1.5, 1.0, 3.0),
            Vec3::new(1.2, 2.5, 5.0),
            0.2,
            [1.0; 3],
        );
        assert_eq!(block.triangles(), 24);
        for lateral in [-9.0, 9.0] {
            let mut stood = Shape::default();
            stood.put(&block, &road, 100.0, |_| lateral, Vec3::ZERO);
            for (part, corners) in stood.corners.chunks(36).enumerate() {
                let places = &stood.places[part * 24..(part + 1) * 24];
                let middle = places.iter().sum::<Vec3>() / 24.0;
                for &[a, b, c] in corners.as_chunks::<3>().0 {
                    let [p, q, r] = [a, b, c].map(|i| stood.places[i as usize]);
                    let normal = (q - p).cross(r - p).normalize();
                    assert!(normal.dot(p - middle) > 0.0, "{lateral}: inside out");
                    assert!(normal.dot(stood.normals[a as usize]) > 0.99);
                }
            }
        }
    }

    /// Finding out where a corner stands takes long, and a piece has thousands of them.
    #[test]
    fn it_asks_once_for_every_z() {
        let mut block = Shape::default();
        block.block(Vec3::ZERO, Vec3::new(2.0, 3.0, 6.0), [1.0; 3]);
        let asked = std::cell::Cell::new(0);
        Shape::default().stand(&block, 0.0, 1.0, |z| {
            asked.set(asked.get() + 1);
            [Vec3::Z * z, Vec3::X, Vec3::Z]
        });
        assert_eq!(asked.get(), 2);
    }
}
