//! The fifth way: colours on a line of their own, with four steps, and alpha between two ends of its own.

use super::{Block, Texel, along, dot, less, line, product};

/// How far along each step is.
const STEPS: [f32; 4] = [0.0, 21.0 / 64.0, 43.0 / 64.0, 1.0];

/// The block, and how far off it is.
pub(super) fn squeezed(block: &Block) -> (u128, f32) {
    const NONE: [f32; 16] = [0.0; 16];
    let colours = [block[0], block[1], block[2], NONE];
    let alphas = [NONE, NONE, NONE, block[3]];
    let (ends, steps, missed) = fitted(&colours, |v| f32::from(seven(v) << 1 | seven(v) >> 6));
    let (alpha, heights, misses) = fitted(&alphas, |v| (v + 0.5).clamp(0.0, 255.0).floor());
    let (ends, steps) = turned(ends, steps);
    let (alpha, heights) = turned(alpha, heights);
    // In two halves: a browser has nothing for 128 bits at once. Alpha's second end lies across both.
    let (mut low, mut at) = (1u64 << 5, 8);
    for c in 0..3 {
        for end in ends {
            low |= u64::from(end[c] as u8 >> 1) << at;
            at += 7;
        }
    }
    let far = alpha[1][3] as u64;
    low |= (alpha[0][3] as u64) << 50 | far << 58;
    let high = far >> 6 | packed(steps) << 2 | packed(heights) << 33;
    (u128::from(high) << 64 | u128::from(low), missed + misses)
}

/// Sixteen steps in 31 bits: the first has one, the others two.
fn packed(steps: [u8; 16]) -> u64 {
    let rest = steps.into_iter().enumerate().skip(1);
    rest.fold(u64::from(steps[0]), |bits, (i, step)| {
        bits | u64::from(step) << (i * 2 - 1)
    })
}

/// In seven bits. The card puts the first of them behind the others to have eight.
fn seven(v: f32) -> u8 {
    (v * (127.0 / 255.0) + 0.5).clamp(0.0, 127.0) as u8
}

/// The best line, its ends as they can be stored, with each texel's step and how far off all are.
fn fitted(block: &Block, stored: impl Fn(f32) -> f32) -> ([Texel; 2], [u8; 16], f32) {
    let store = |ends: [Texel; 2]| ends.map(|end| end.map(&stored));
    let (from, to) = line(block);
    let mut ends = store([from, to]);
    let (mut steps, mut missed) = nearest(block, ends);
    for _ in 0..2 {
        let better = store(super::fitted(block, &steps, &STEPS));
        let (closer, misses) = nearest(block, better);
        if misses >= missed {
            break;
        }
        (ends, steps, missed) = (better, closer, misses);
    }
    (ends, steps, missed)
}

fn nearest(block: &Block, [from, to]: [Texel; 2]) -> ([u8; 16], f32) {
    let way = less(to, from);
    let scale = 3.0 / dot(way, way).max(1e-6);
    let steps = along(block, from, way).map(|t| (t * scale + 0.5).clamp(0.0, 3.0) as u8);
    let t = steps.map(|step| STEPS[usize::from(step & 3)]);
    let missed = (0..4).map(|c| {
        let d: [f32; 16] = std::array::from_fn(|i| from[c] + way[c] * t[i] - block[c][i]);
        product(&d, &d)
    });
    (steps, missed.sum())
}

/// The first step has one bit less: if it needs it, the line is turned round.
fn turned([from, to]: [Texel; 2], steps: [u8; 16]) -> ([Texel; 2], [u8; 16]) {
    if steps[0] > 1 {
        ([to, from], steps.map(|step| 3 - step))
    } else {
        ([from, to], steps)
    }
}

/// What the card makes of a block, read by `get(at, many)`.
#[cfg(test)]
pub(super) fn drawn(get: impl Fn(u32, u32) -> i32) -> [[u8; 4]; 16] {
    assert_eq!(get(6, 2), 0, "alpha is where it belongs");
    let end = |c: u32, e: u32| {
        if c == 3 {
            return get(50 + e * 8, 8);
        }
        let seven = get(8 + c * 14 + e * 7, 7);
        seven << 1 | seven >> 6
    };
    let step = |from: u32, i: u32| {
        let step = if i == 0 {
            get(from, 1)
        } else {
            get(from + i * 2 - 1, 2)
        };
        [0, 21, 43, 64][step as usize]
    };
    std::array::from_fn(|i| {
        std::array::from_fn(|c| {
            let t = step(if c == 3 { 97 } else { 66 }, i as u32);
            let c = c as u32;
            (((64 - t) * end(c, 0) + t * end(c, 1) + 32) >> 6) as u8
        })
    })
}
