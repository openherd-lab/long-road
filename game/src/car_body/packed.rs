//! Reads an artist's car as `tools/car_steps.py` writes it: whole numbers, and of each only how far
//! it is from the one before, so that there's less to download.

use super::{panels::Panel, shape::Shape};
use bevy::prelude::*;

/// How long a normal is, in whole numbers.
const LONG: i32 = 32767;

/// Reads what's packed, from its start to its end.
pub struct Packed(pub &'static [u8]);

impl Packed {
    fn many(&mut self, count: usize) -> &'static [u8] {
        let (now, rest) = self.0.split_at(count);
        self.0 = rest;
        now
    }

    fn take<T>(&mut self, read: impl Fn([u8; 4]) -> T) -> T {
        read(self.many(4).try_into().unwrap())
    }

    fn three(&mut self) -> Vec3 {
        Vec3::from_array(std::array::from_fn(|_| self.take(f32::from_le_bytes)))
    }

    /// `count` numbers of so many bytes: first the lowest byte of each, then the next one of each.
    fn numbers<const BYTES: usize>(
        &mut self,
        count: usize,
    ) -> impl Iterator<Item = u32> + use<BYTES> {
        let parts: [&[u8]; BYTES] = std::array::from_fn(|_| self.many(count));
        (0..count).map(move |i| {
            let bytes = parts.iter().rev();
            bytes.fold(0, |number, part| number << 8 | u32::from(part[i]))
        })
    }

    /// The same, from one to the next.
    fn steps<const BYTES: usize>(
        &mut self,
        count: usize,
    ) -> impl Iterator<Item = u32> + use<BYTES> {
        let most = u32::MAX >> (32 - 8 * BYTES);
        self.numbers::<BYTES>(count).scan(0u32, move |now, step| {
            *now = now.wrapping_add_signed(unfolded(step)) & most;
            Some(*now)
        })
    }

    /// Where each corner is along `N` sides, 0 to 1.
    fn along<const N: usize>(&mut self, corners: usize) -> Vec<[f32; N]> {
        let mut all = vec![[0.0; N]; corners];
        for side in 0..N {
            for (corner, now) in all.iter_mut().zip(self.steps::<2>(corners)) {
                corner[side] = now as f32 / 65535.0;
            }
        }
        all
    }

    /// The third side of a normal follows from the other two, but for a little and for its sign.
    fn normals(&mut self, corners: usize) -> Vec<[f32; 3]> {
        let [x, y] = [(); 2].map(|()| {
            self.steps::<2>(corners)
                .map(|now| i32::from(now as u16 as i16))
        });
        let off = self.numbers::<2>(corners).map(unfolded);
        let behind = self.numbers::<1>(corners).map(|behind| behind == 1);
        x.zip(y)
            .zip(off.zip(behind))
            .map(|((x, y), (off, behind))| {
                let z = third(x, y) + off;
                [x, y, if behind { -z } else { z }].map(|side| side as f32 / LONG as f32)
            })
            .collect()
    }

    /// Its corners lie in a box. Each has one of the looks, which are colours as in `shape.rs`, and
    /// how open to the light it is. If its maker painted it, it has a place on the picture too.
    pub fn shape(&mut self) -> Shape {
        let [corners, indices, looks, painted] =
            std::array::from_fn(|_| self.take(u32::from_le_bytes) as usize);
        let (low, size) = (self.three(), self.three());
        let looks: Vec<[f32; 4]> = (0..looks)
            .map(|_| std::array::from_fn(|_| self.take(f32::from_le_bytes)))
            .collect();
        let positions = self.along::<3>(corners).into_iter();
        let positions = positions.map(|at| (low + size * Vec3::from(at)).to_array());
        let normals = self.normals(corners);
        let which = self.steps::<1>(corners);
        let colours = which.zip(self.steps::<1>(corners)).map(|(which, open)| {
            let [r, g, b, a] = looks[which as usize];
            [r, g, b, a - (1.0 - open as f32 / 255.0)]
        });
        let places = self.along::<2>(if painted == 1 { corners } else { 0 });
        // How far below the first corner nobody has used yet.
        let mut new = 0;
        let used = self.numbers::<4>(indices).map(|below| {
            let corner = new - below;
            new = new.max(corner + 1);
            corner
        });
        Shape {
            positions: positions.collect(),
            normals,
            colours: colours.collect(),
            places,
            indices: used.collect(),
            ..default()
        }
    }

    pub fn panel(&mut self) -> Panel {
        let [paint, matte, chrome, glass, under] = std::array::from_fn(|_| self.shape());
        Panel {
            paint,
            matte,
            chrome,
            glass,
            under,
        }
    }
}

/// 0, 1, 2, 3, 4 stand for 0, -1, 1, -2, 2 and so on.
fn unfolded(step: u32) -> i32 {
    (step >> 1) as i32 ^ -((step & 1) as i32)
}

/// How far a normal goes along its last side, as `third` in `tools/car_steps.py` has it.
fn third(x: i32, y: i32) -> i32 {
    f64::from((LONG * LONG - x * x - y * y).max(0))
        .sqrt()
        .round() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_steps_go_both_ways() {
        let steps = [0, 1, 2, 3, 4, 65535].map(unfolded);
        assert_eq!(steps, [0, -1, 1, -2, 2, -32768]);
    }

    #[test]
    fn every_car_is_read_to_its_end() {
        let files: [&[u8]; 4] = [
            include_bytes!("../../assets/car/howl.bin"),
            include_bytes!("../../assets/car/racer.bin"),
            include_bytes!("../../assets/car/ironvale.bin"),
            include_bytes!("../../assets/car/concept.bin"),
        ];
        for file in files {
            let mut packed = Packed(file);
            while !packed.0.is_empty() {
                let shape = packed.shape();
                let corners = shape.positions.len() as u32;
                assert_eq!(shape.indices.len() % 3, 0);
                assert_eq!(
                    shape.indices.iter().max().map_or(0, |last| last + 1),
                    corners
                );
                // One long, but for a few corners between faces that look opposite ways.
                let askew = shape
                    .normals
                    .iter()
                    .filter(|&&n| (Vec3::from(n).length() - 1.0).abs() > 0.01);
                assert!(askew.count() * 50 <= shape.normals.len());
            }
        }
    }
}
