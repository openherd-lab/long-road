//! What blades.wesl needs to know of the ground: a square of it round the eye, kept on the graphics
//! card. As we go, what's left behind is written over with what comes.

use crate::look::{lie::Lie, photo::blotch, plants::meadow};
use bevy::{
    prelude::*,
    render::{
        render_resource::{Buffer, BufferDescriptor, BufferUsages},
        renderer::{RenderDevice, RenderQueue},
    },
};
use road::{Ground, HALF_WIDTH, Road, SHOULDER, Surface, Way, side};
use std::ops::Range;

/// Cells along a side, and metres along a cell's. blades.wesl has them too.
const CELLS: i32 = 128;
const CELL: f32 = 0.5;
pub const WIDE: f32 = CELLS as f32 * CELL;
/// Metres from the middle of the road to where the blades end, and where they start to.
const END: f32 = 28.5;
const THINS: f32 = 21.0;
const BYTES: usize = size_of::<Vec4>();
/// So many pieces are written one by one. If there are more, all that lies between them goes along:
/// for a browser one long write is much less work than a hundred short ones.
const PIECES: usize = 4;

pub struct Soil {
    pub buffer: Buffer,
    /// Height, how much grows (0 to 1), how much sun, how dry; on the race track's lawn that's `LAWN` less
    /// how dry. Each cell is for the nearest place to
    /// the eye that's a whole number of squares from it.
    cells: Vec<Vec4>,
    /// The same as the graphics card has it.
    bytes: Vec<[u8; BYTES]>,
    /// Which place each is for now.
    owners: Vec<IVec2>,
    middle: Option<IVec2>,
}

fn slot(cell: IVec2) -> usize {
    let at = cell.rem_euclid(IVec2::splat(CELLS));
    (at.y * CELLS + at.x) as usize
}

impl Soil {
    pub fn new(device: &RenderDevice) -> Self {
        let many = (CELLS * CELLS) as usize;
        Self {
            buffer: device.create_buffer(&BufferDescriptor {
                label: Some("soil"),
                size: (many * BYTES) as u64,
                usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }),
            cells: vec![Vec4::ZERO; many],
            bytes: vec![[0; BYTES]; many],
            owners: vec![IVec2::MAX; many],
            middle: None,
        }
    }

    /// Brings it up to date for an eye there.
    pub fn follow(&mut self, road: &Road, lie: &mut Lie, eye: Vec2, queue: &RenderQueue) {
        // Sideways two cells at a time: each such step changes every row.
        let middle = (eye / CELL).floor().as_ivec2();
        let middle = IVec2::new(middle.x & !1, middle.y);
        if self.middle == Some(middle) {
            return;
        }
        self.middle = Some(middle);
        let half = CELLS / 2;
        let mut changed = Vec::new();
        for j in middle.y - half..middle.y + half {
            for i in middle.x - half..middle.x + half {
                let cell = IVec2::new(i, j);
                let slot = slot(cell);
                if self.owners[slot] != cell {
                    self.owners[slot] = cell;
                    let cell = look(road, lie, cell.as_vec2() * CELL);
                    self.cells[slot] = cell;
                    self.bytes[slot] = bytes(cell);
                    changed.push(slot);
                }
            }
        }
        for slots in pieces(changed) {
            let first = (slots.start * BYTES) as u64;
            queue.write_buffer(&self.buffer, first, self.bytes[slots].as_flattened());
        }
    }

    /// The lowest and highest ground in the square from `corner` on, if anything grows there.
    pub fn grows(&self, corner: Vec2, wide: f32) -> Option<(f32, f32)> {
        let first = (corner / CELL).floor().as_ivec2();
        let many = (wide / CELL) as i32;
        let cells = (0..=many)
            .flat_map(|j| (0..=many).map(move |i| slot(first + IVec2::new(i, j))))
            .map(|slot| self.cells[slot]);
        cells
            .clone()
            .any(|cell| cell.y > 0.0)
            .then(|| cells.fold((f32::MAX, f32::MIN), |(a, b), c| (a.min(c.x), b.max(c.x))))
    }
}

fn bytes(cell: Vec4) -> [u8; BYTES] {
    let mut all = [0; BYTES];
    for (to, number) in all.as_chunks_mut().0.iter_mut().zip(cell.to_array()) {
        *to = number.to_le_bytes();
    }
    all
}

/// What has to be written so that all of these are.
fn pieces(mut changed: Vec<usize>) -> Vec<Range<usize>> {
    changed.sort_unstable();
    let pieces = changed.chunk_by(|a, b| a + 1 == *b);
    let mut pieces: Vec<_> = pieces.map(|run| run[0]..run[0] + run.len()).collect();
    if pieces.len() > PIECES {
        let end = pieces[pieces.len() - 1].end;
        pieces.truncate(1);
        pieces[0].end = end;
    }
    pieces
}

fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// `noise` in ground.wesl, so that blades begin where the ground turns green.
fn noise(p: Vec2) -> f32 {
    let i = p.floor().as_ivec2();
    let u = p - p.floor();
    let u = u * u * (3.0 - 2.0 * u);
    let row = |y| blotch(i.x, y).lerp(blotch(i.x + 1, y), u.x);
    row(i.y).lerp(row(i.y + 1), u.y)
}

/// Whether it's the road's own gravel, on which grass creeps in from outside, and not a lay-by.
fn creeps(road: &Road, ground: &Ground, z: f32) -> bool {
    let frame = road.on_near(ground.way, ground.s, z);
    let outer = frame.half_width + SHOULDER + 0.2;
    let beyond = frame.pos + frame.right * ground.lateral.signum() * outer;
    road.ground(beyond.x, beyond.z).surface == Surface::Grass
}

/// What the fourth number of a cell is on the race track, for the greenest grass.
const LAWN: f32 = -1.0;
/// How much grows on a lawn: all its blades, and no stalks.
const CUT: f32 = 0.12;

/// The race track's lawn, as dry in the same places as `mown` in track.wesl paints the ground.
fn lawn(ground: &Ground, sun: impl FnOnce() -> f32, p: Vec2) -> Vec4 {
    if ground.surface != Surface::Grass {
        return Vec4::new(ground.height, 0.0, 0.0, LAWN);
    }
    let patchy = noise(p * 0.42 + 17.0) * 0.45
        + noise(p * 1.15 + 5.0) * 0.27
        + noise(p * 4.1 + 29.0) * 0.16
        + noise(p * 0.11 + 7.0) * 0.12;
    let dry = smooth(0.46, 0.74, patchy);
    Vec4::new(ground.height, CUT, sun(), LAWN - dry)
}

fn look(road: &Road, lie: &mut Lie, p: Vec2) -> Vec4 {
    let ground = road.ground(p.x, p.y);
    if ground.way == Way::Lap {
        return lawn(&ground, || lie.sun(road, p.x, p.y), p);
    }
    let bare = Vec4::new(ground.height, 0.0, 0.0, 0.0);
    // As if each road were as wide as the long one.
    let out = match ground.way {
        Way::Long => ground.lateral.abs(),
        Way::Side => ground.lateral.abs() + HALF_WIDTH - side::HALF,
        Way::Lap => unreachable!("it has a lawn"),
    };
    // How far it is from the road's middle as far as the gravel goes: its edge in ground.wesl.
    let ragged = (noise(p * 0.63 + 3.0) - 0.5) * 2.1 + (noise(p * 0.11 + 7.0) - 0.5) * 1.5;
    let edge = out + ragged;
    if out < HALF_WIDTH + 0.6 || out > END || edge < 4.2 || ground.normal.y < 0.75 {
        return bare;
    }
    if ground.surface != Surface::Grass && !creeps(road, &ground, p.y) {
        return bare;
    }
    let (dry, clump) = meadow(p.x, p.y);
    // At the gravel it's short, but no lawn: ankle-high after a step. At the other end they leave one by one.
    let starts = smooth(3.3, 7.6, edge + 0.4 * clump).max(0.02);
    let ends = 1.0 - smooth(THINS, END, out);
    let drawn = lie.drawn(p.x, p.y).filter(|_| out > 19.0);
    let height = drawn.map_or(ground.height, |(height, _)| height);
    let sun = lie.sun(road, p.x, p.y) * lie.woods(p.x, height + 0.2, p.y, 2.0);
    // Cut often, it's short and never gets to be straw.
    let (mown, dry) = if ground.way == Way::Long && road.mown(ground.s) {
        (0.35, dry * 0.3)
    } else {
        (1.0, dry)
    };
    let grows = starts * ends * (0.78 + 0.22 * clump) * mown;
    Vec4::new(height, grows, sun, dry)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_step_to_the_side_is_one_write_with_every_row_in_it() {
        let wide = CELLS as usize;
        let changed: Vec<usize> = (0..wide)
            .flat_map(|row| [row * wide + 7, row * wide + 8])
            .collect();
        let written = pieces(changed.clone());
        assert_eq!(written.len(), 1);
        assert!(changed.iter().all(|slot| written[0].contains(slot)));
    }

    #[test]
    fn a_step_ahead_writes_no_more_than_its_row() {
        let row = pieces((256..384).rev().collect());
        assert_eq!((row.len(), &row[0]), (1, &(256..384)));
        assert_eq!(pieces(vec![9, 3, 4]), [3..5, 9..10]);
        assert!(pieces(Vec::new()).is_empty());
    }

    #[test]
    fn the_card_gets_the_four_numbers_in_their_order() {
        let sent = bytes(Vec4::new(1.0, -2.5, 0.25, 3.0));
        let read = |i: usize| f32::from_le_bytes(sent[i * 4..][..4].try_into().unwrap());
        assert_eq!([0, 1, 2, 3].map(read), [1.0, -2.5, 0.25, 3.0]);
    }

    /// Beside the race track's asphalt grass grows, on it and in the gravel none, and looking up a row of
    /// it takes no time one would notice at 250 km/h.
    #[test]
    fn the_race_track_has_a_lawn() {
        let (road, mut lie) = (Road::track(), Lie::default());
        let mut grown = 0;
        // From the end of the pit lane to where it begins.
        for i in 30..430 {
            let frame = road.at(i as f32 * 11.0);
            let mut at = |out: f32| {
                let p = frame.pos + frame.right * out;
                look(&road, &mut lie, p.xz())
            };
            assert_eq!(at(0.0).y, 0.0);
            assert_eq!(at(frame.half_width - 0.5).y, 0.0);
            let beside = at(frame.half_width + 5.5);
            assert!(beside.w <= LAWN && beside.w >= LAWN - 1.0);
            grown += i32::from(beside.y > 0.0);
        }
        assert!(grown > 380, "{grown} of 400");
        let begun = std::time::Instant::now();
        let from = road.at(300.0).pos.xz();
        for i in 0..CELLS * 20 {
            let p = from + Vec2::new((i % CELLS) as f32 - 64.0, (i / CELLS) as f32) * CELL;
            std::hint::black_box(look(&road, &mut lie, p));
        }
        println!("a row takes {:?}", begun.elapsed() / 20);
    }
}
