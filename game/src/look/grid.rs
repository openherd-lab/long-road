//! A map of squares that's quick to walk over: they lie in tiles, and a walk looks for each tile once.

use bevy::platform::collections::HashMap;

const SIDE: i32 = 32;

pub type Square = (i32, i32);

/// Something for each square, or nothing yet.
pub struct Grid<T> {
    tiles: HashMap<Square, Box<[Option<T>]>>,
}

impl<T> Default for Grid<T> {
    fn default() -> Self {
        Self {
            tiles: HashMap::default(),
        }
    }
}

/// Reads a `Grid`, and remembers the tile it was in last.
pub struct Walk<'a, T> {
    grid: &'a Grid<T>,
    tile: Square,
    squares: Option<&'a [Option<T>]>,
}

fn place((i, j): Square) -> (Square, usize) {
    let within = i.rem_euclid(SIDE) * SIDE + j.rem_euclid(SIDE);
    ((i.div_euclid(SIDE), j.div_euclid(SIDE)), within as usize)
}

impl<T: Copy> Grid<T> {
    pub fn walk(&self) -> Walk<'_, T> {
        Walk {
            grid: self,
            tile: (i32::MAX, i32::MAX),
            squares: None,
        }
    }

    pub fn get(&self, at: Square) -> Option<T> {
        let (tile, within) = place(at);
        self.tiles.get(&tile)?[within]
    }

    pub fn at(&mut self, at: Square) -> &mut Option<T> {
        let (tile, within) = place(at);
        let empty = || vec![None; (SIDE * SIDE) as usize].into_boxed_slice();
        &mut self.tiles.entry(tile).or_insert_with(empty)[within]
    }

    /// Forgets the tiles that lie wholly beyond this second number.
    pub fn forget(&mut self, past: f32) {
        self.tiles.retain(|&(_, j), _| (j * SIDE) as f32 <= past);
    }
}

impl<T: Copy> Walk<'_, T> {
    pub fn get(&mut self, at: Square) -> Option<T> {
        let (tile, within) = place(at);
        if tile != self.tile {
            self.tile = tile;
            self.squares = self.grid.tiles.get(&tile).map(|squares| &**squares);
        }
        self.squares?[within]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_walk_finds_what_was_put_there() {
        let mut grid = Grid::default();
        for i in -40..40 {
            *grid.at((i, i * 3)) = Some(i);
        }
        let mut walk = grid.walk();
        for i in -40..40 {
            assert_eq!(walk.get((i, i * 3)), Some(i));
            assert_eq!(walk.get((i, i * 3 + 1)), None);
            assert_eq!(grid.get((i, i * 3)), Some(i));
        }
        // What's ahead has the smaller numbers: it stays.
        grid.forget(-1.0);
        assert_eq!(grid.get((-10, -30)), Some(-10));
        assert_eq!(grid.get((10, 30)), None);
    }
}
