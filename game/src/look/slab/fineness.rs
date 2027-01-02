//! How fine the grid is, tile by tile.

use crate::look::ground::TILE;
use bevy::platform::collections::HashMap;
use road::Road;

/// How far the middle of each tile is from the nearest road, and from the race track.
pub type Sides = HashMap<(i32, i32), (f32, f32)>;

/// Into how many parts a tile is cut along each side: more near a road.
pub struct Fineness<'a> {
    pub road: &'a Road,
    pub sides: &'a mut Sides,
}

/// So near, metres, a tile is as fine as it gets.
const NEAR: f32 = 75.0;

impl Fineness<'_> {
    fn sides(&mut self, i: i32, j: i32) -> (f32, f32) {
        *self.sides.entry((i, j)).or_insert_with(|| {
            let (x, z) = ((i as f32 + 0.5) * TILE, (j as f32 + 0.5) * TILE);
            super::side::off_each(self.road, x, z)
        })
    }

    pub fn of(&mut self, i: i32, j: i32) -> i32 {
        let (roads, lap) = self.sides(i, j);
        if roads < NEAR {
            4
        } else if roads.min(lap) < 230.0 {
            // Beside the track too: its own strip is wide, and there are no ditches.
            2
        } else {
            1
        }
    }

    /// Whether a strip may lie over it.
    pub fn is_near(&mut self, i: i32, j: i32) -> bool {
        let (roads, lap) = self.sides(i, j);
        roads.min(lap) < NEAR
    }
}
