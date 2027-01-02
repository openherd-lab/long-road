//! What one slab has found out about its land. Its corners ask for the same places again and again.

use super::side::off_road;
use crate::look::grid::Grid;
use road::Road;

/// Everything asked for lies on a grid of so many metres, so what's kept is exactly what was asked.
const APART: f32 = 2.0;

#[derive(Default)]
pub struct Known {
    heights: Grid<f32>,
    sides: Grid<f32>,
}

fn square(x: f32, z: f32) -> (i32, i32) {
    ((x / APART) as i32, (z / APART) as i32)
}

impl Known {
    pub fn height(&mut self, road: &Road, x: f32, z: f32) -> f32 {
        let height = self.heights.at(square(x, z));
        *height.get_or_insert_with(|| road.height(x, z))
    }

    /// How far it is from a road, as in `off_road`.
    pub fn side(&mut self, road: &Road, x: f32, z: f32) -> f32 {
        let side = self.sides.at(square(x, z));
        *side.get_or_insert_with(|| off_road(road, x, z))
    }
}
