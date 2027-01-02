//! The corners of a piece of ground, while it's being put together.

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

/// Every so many rows a strip has one from afar, and these of its columns, as places in `ACROSS`: where
/// the asphalt, the verge and the land begin, and the crown between.
const ROWS_APART: usize = 4;
const FROM_AFAR: [usize; 11] = [0, 2, 4, 8, 10, 15, 20, 22, 26, 28, 30];

#[derive(Default)]
pub struct Sheet {
    pub positions: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub uvs: Vec<Vec2>,
    pub colours: Vec<Vec4>,
    pub indices: Vec<u32>,
}

impl Sheet {
    /// A road's strip for who's far from it, with a twelfth of the triangles. `columns` is how many it has.
    pub fn coarser(&self, columns: usize) -> Self {
        let rows = self.positions.len() / columns - 1;
        let fewer = rows.div_ceil(ROWS_APART);
        let mut all = Self::default();
        for row in 0..=fewer {
            for column in FROM_AFAR {
                // The last one is the same, or there would be a gap to the next strip.
                let i = (row * ROWS_APART).min(rows) * columns + column;
                all.positions.push(self.positions[i]);
                all.normals.push(self.normals[i]);
                all.uvs.push(self.uvs[i]);
                all.colours.push(self.colours[i]);
            }
        }
        all.join(fewer, FROM_AFAR.len());
        all
    }

    /// Normals and triangles for `rows` + 1 rows of points as in `ACROSS`.
    pub fn join_rows(&mut self, rows: usize) {
        let columns = super::ACROSS.len();
        for row in 0..=rows {
            for column in 0..columns {
                let at = |r: usize, c: usize| self.positions[r * columns + c];
                let side = at(row, (column + 1).min(columns - 2).max(1))
                    - at(row, column.saturating_sub(1).max(1).min(columns - 3));
                let along = at((row + 1).min(rows), column) - at(row.saturating_sub(1), column);
                self.normals.push(side.cross(along).normalize_or(Vec3::Y));
            }
        }
        self.join(rows, columns);
    }

    /// Two triangles between any four points of `rows` + 1 rows.
    pub fn join(&mut self, rows: usize, columns: usize) {
        for row in 0..rows {
            for column in 0..columns - 1 {
                let a = (row * columns + column) as u32;
                let b = a + columns as u32;
                self.indices.extend([a, a + 1, b, b, a + 1, b + 1]);
            }
        }
    }

    pub fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colours)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::look::slab::ACROSS;

    #[test]
    fn a_strip_from_afar_ends_where_it_does_from_near() {
        let columns = ACROSS.len();
        for rows in [47, 48, 50] {
            let places =
                (0..=rows).flat_map(|row| ACROSS.map(|x| Vec3::new(x, 0.0, -2.0 * row as f32)));
            let positions: Vec<Vec3> = places.collect();
            let many = positions.len();
            let strip = Sheet {
                normals: vec![Vec3::Y; many],
                uvs: vec![Vec2::ZERO; many],
                colours: vec![Vec4::ONE; many],
                positions,
                ..default()
            };
            let far = strip.coarser(columns);
            assert_eq!(far.positions.first(), strip.positions.first());
            assert_eq!(far.positions.last(), strip.positions.last());
            assert!(far.indices.len() / 3 <= rows * (columns - 1) * 2 / 11);
            assert!(
                far.indices
                    .iter()
                    .all(|i| (*i as usize) < far.positions.len())
            );
            // It has the edge of the asphalt and its middle.
            assert!(
                [0.0, 3.75, -3.75]
                    .iter()
                    .all(|x| far.positions.iter().any(|p| p.x == *x))
            );
        }
    }
}
