//! How the land lies, and what the sun doesn't reach beyond the shadow map.

use super::{grid::Grid, ground::TILE, sun_direction};
use bevy::platform::collections::{HashMap, HashSet};
use bevy::prelude::*;
use road::{Kind, Road};

/// How the land lies: heights, sun and trees on coarse grids, kept once worked out.
#[derive(Resource, Default)]
pub struct Lie {
    heights: Grid<f32>,
    suns: Grid<f32>,
    /// Squares of `CROWN` metres: the lowest and highest leaves.
    crowns: Grid<(f32, f32)>,
    /// The corners of the far tiles as they're drawn, by tile: see `drawn`.
    tiles: HashMap<(i32, i32), Corners>,
    /// Which miles' trees are in `crowns`.
    planted: HashSet<i64>,
}

pub const COARSE: f32 = 16.0;

/// The heights of a tile cut into `n` by `n` squares, row by row.
pub struct Corners {
    pub n: i32,
    pub heights: Vec<f32>,
}

const CROWN: f32 = 4.0;

fn mix4(x: f32, z: f32, size: f32, mut at: impl FnMut(i32, i32) -> f32) -> f32 {
    let (x, z) = (x / size, z / size);
    let (i, j) = (x.floor(), z.floor());
    let (u, v) = (x - i, z - j);
    let (i, j) = (i as i32, j as i32);
    let near = at(i, j) * (1.0 - u) + at(i + 1, j) * u;
    let far = at(i, j + 1) * (1.0 - u) + at(i + 1, j + 1) * u;
    near * (1.0 - v) + far * v
}

impl Lie {
    pub fn height(&mut self, road: &Road, x: f32, z: f32) -> f32 {
        let heights = &mut self.heights;
        mix4(x, z, COARSE, |i, j| {
            *heights
                .at((i, j))
                .get_or_insert_with(|| road.height(i as f32 * COARSE, j as f32 * COARSE))
        })
    }

    pub fn draws(&mut self, tile: (i32, i32), corners: Corners) {
        self.tiles.insert(tile, corners);
    }

    /// How high the ground is drawn here, and how steep, where that's coarser than the land itself.
    /// What stands on the land there would hang over the picture of it, or be buried.
    pub fn drawn(&self, x: f32, z: f32) -> Option<(f32, f32)> {
        let (u, v) = (x / TILE, z / TILE);
        let Corners { n, heights } = self.tiles.get(&(u.floor() as i32, v.floor() as i32))?;
        let (u, v) = (u.rem_euclid(1.0) * *n as f32, v.rem_euclid(1.0) * *n as f32);
        let (a, b) = ((u as i32).min(n - 1), (v as i32).min(n - 1));
        let (u, v) = (u - a as f32, v - b as f32);
        let at = |a: i32, b: i32| heights[(b * (n + 1) + a) as usize];
        let (right, near) = (at(a + 1, b), at(a, b + 1));
        // The two triangles of a square meet from its right corner to its near one.
        let (corner, along, across) = if u + v < 1.0 {
            let y = at(a, b);
            (y, right - y, near - y)
        } else {
            let y = at(a + 1, b + 1);
            (right + near - y, y - near, y - right)
        };
        let steep = Vec2::new(along, across).length() * *n as f32 / TILE;
        Some((corner + along * u + across * v, steep))
    }

    /// How much sun comes over the hills, 0 to 1.
    pub fn sun(&mut self, road: &Road, x: f32, z: f32) -> f32 {
        let sun = sun_direction();
        let flat = sun.xz().length();
        mix4(x, z, COARSE, |i, j| {
            if let Some(known) = self.suns.get((i, j)) {
                return known;
            }
            let from = Vec2::new(i as f32, j as f32) * COARSE;
            let y = self.height(road, from.x, from.y) + 1.0;
            let mut clear: f32 = 1.0;
            let mut d = 14.0;
            while d < 650.0 {
                let p = from + sun.xz() / flat * d;
                let over = y + sun.y / flat * d - self.height(road, p.x, p.y);
                clear = clear.min(over / (d * 0.02) + 0.5);
                if clear <= 0.0 {
                    break;
                }
                d *= 1.16;
            }
            let clear = clear.clamp(0.0, 1.0);
            *self.suns.at((i, j)) = Some(clear);
            clear
        })
    }

    /// How much sun comes past the trees to `y` metres high, 0 to 1.
    pub fn woods(&self, x: f32, y: f32, z: f32, from: f32) -> f32 {
        let sun = sun_direction();
        let flat = sun.xz().length();
        let mut crowns = self.crowns.walk();
        let mut clear = 1.0;
        let mut d = from;
        while d < 120.0 {
            let p = Vec2::new(x, z) + sun.xz() / flat * d;
            let at = y + sun.y / flat * d;
            let cell = ((p.x / CROWN).floor() as i32, (p.y / CROWN).floor() as i32);
            if let Some((low, high)) = crowns.get(cell)
                && at > low
                && at < high
            {
                clear *= 0.62;
            }
            d += CROWN;
        }
        clear
    }

    /// How thick the trees stand here, 0 to 1.
    pub fn wooded(&self, x: f32, z: f32) -> f32 {
        let (i, j) = ((x / CROWN).floor() as i32, (z / CROWN).floor() as i32);
        let mut crowns = self.crowns.walk();
        let mut n = 0.0;
        for a in -2..=2 {
            for b in -2..=2 {
                if crowns.get((i + a, j + b)).is_some() {
                    n += 1.0;
                }
            }
        }
        (n / 14.0f32).min(1.0)
    }

    /// Knows a mile's trees from now on. Says whether it hadn't before: that takes a while.
    pub fn plant(&mut self, road: &Road, index: i64) -> bool {
        if !self.planted.insert(index) {
            return false;
        }
        let mile = road.placed(index);
        for prop in mile.props() {
            let (tall, wide, bare) = match prop.kind {
                Kind::Pine => (17.0, 3.0, 0.30),
                Kind::Broadleaf => (11.0, 5.0, 0.22),
                _ => continue,
            };
            let p = prop.pos + mile.origin;
            let (tall, wide) = (tall * prop.scale, wide * prop.scale);
            let (from, to) = ((p.xz() - wide * 0.8) / CROWN, (p.xz() + wide * 0.8) / CROWN);
            for i in from.x.floor() as i32..=to.x.floor() as i32 {
                for j in from.y.floor() as i32..=to.y.floor() as i32 {
                    let (low, high) = (p.y + tall * bare, p.y + tall * 0.95);
                    let crown = self.crowns.at((i, j)).get_or_insert((low, high));
                    *crown = (crown.0.min(low), crown.1.max(high));
                }
            }
        }
        true
    }

    pub fn forget(&mut self, past_z: f32) {
        self.heights.forget(past_z / COARSE);
        self.suns.forget(past_z / COARSE);
        self.crowns.forget(past_z / CROWN);
        self.tiles.retain(|&(_, j), _| j as f32 * TILE <= past_z);
    }
}
