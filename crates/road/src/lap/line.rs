//! The lap's line, from the file of whoever measured it: made even, and how it bends and climbs.

use super::{Sample, land::Land, soft, turn, way};
use crate::noise::lerp;
use glam::Vec2;

/// The narrowest places in the file are mistakes of whoever measured them from above.
const NARROWEST: f32 = 5.0;

/// The asphalt's middle and half its width, from the file's line, which doesn't lie quite in the middle.
pub(super) fn middle(file: &str) -> Vec<(Vec2, f32)> {
    let rows: Vec<[f32; 4]> = file
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
        .map(|line| {
            let mut numbers = line.split(',').map(|n| n.trim().parse().expect("a number"));
            std::array::from_fn(|_| numbers.next().expect("four numbers"))
        })
        .collect();
    let n = rows.len();
    // East is +X, and north is -Z.
    let at = |i: usize| Vec2::new(rows[i][0], -rows[i][1]);
    (0..n)
        .map(|i| {
            let way = (at((i + 1) % n) - at((i + n - 1) % n)).normalize();
            let sides = soft(n, i, 6, |j| Vec2::new(rows[j][2], rows[j][3]));
            let right = Vec2::new(-way.y, way.x);
            let half = ((sides.x + sides.y) * 0.5).max(NARROWEST);
            (at(i) + right * (sides.x - sides.y) * 0.5, half)
        })
        .collect()
}

/// The same line with a point about every metre, and how far apart they are.
pub(super) fn even(points: &[(Vec2, f32)]) -> (Vec<(Vec2, f32)>, f32) {
    const FINE: usize = 16;
    let n = points.len();
    let mut fine = Vec::with_capacity(n * FINE + 1);
    for i in 0..n {
        let [a, b, c, d] = [n - 1, 0, 1, 2].map(|k| points[(i + k) % n]);
        for k in 0..FINE {
            let t = k as f32 / FINE as f32;
            fine.push((curve([a.0, b.0, c.0, d.0], t), lerp(b.1, c.1, t)));
        }
    }
    fine.push(fine[0]);
    let mut lengths = vec![0.0f32];
    for pair in fine.windows(2) {
        lengths.push(lengths[lengths.len() - 1] + pair[0].0.distance(pair[1].0));
    }
    let length = lengths[lengths.len() - 1];
    let count = length.round() as usize;
    let step = length / count as f32;
    let mut i = 0;
    let line = (0..count)
        .map(|k| {
            let s = k as f32 * step;
            while lengths[i + 1] < s {
                i += 1;
            }
            let t = (s - lengths[i]) / (lengths[i + 1] - lengths[i]).max(1e-6);
            (
                fine[i].0.lerp(fine[i + 1].0, t),
                lerp(fine[i].1, fine[i + 1].1, t),
            )
        })
        .collect();
    (line, step)
}

/// Through the two in the middle, with no corners (Catmull and Rom's).
fn curve([a, b, c, d]: [Vec2; 4], t: f32) -> Vec2 {
    let (t2, t3) = (t * t, t * t * t);
    (b * 2.0
        + (c - a) * t
        + (a * 2.0 - b * 5.0 + c * 4.0 - d) * t2
        + (b * 3.0 - a - c * 3.0 + d) * t3)
        * 0.5
}

pub(super) fn measure(line: &[(Vec2, f32)], step: f32, land: &Land) -> Vec<Sample> {
    let n = line.len();
    let at: Vec<Vec2> = (0..n).map(|i| soft(n, i, 5, |j| line[j].0)).collect();
    let (after, before) = (|i: usize| (i + 1) % n, |i: usize| (i + n - 1) % n);
    let heading: Vec<f32> = (0..n)
        .map(|i| {
            let way = at[after(i)] - at[before(i)];
            way.x.atan2(-way.y)
        })
        .collect();
    let bend = |i: usize| turn(heading[after(i)] - heading[before(i)]) / (2.0 * step);
    // The land is only known every 60 m, and nobody builds a race track over every hump of it.
    let high: Vec<f32> = at.iter().map(|p| land.height(p.x, p.y)).collect();
    let y: Vec<f32> = (0..n).map(|i| soft(n, i, 180, |j| high[j])).collect();
    (0..n)
        .map(|i| Sample {
            at: at[i],
            y: y[i],
            heading: heading[i],
            way: way(heading[i]),
            curvature: soft(n, i, 5, bend),
            grade: (y[after(i)] - y[before(i)]) / (2.0 * step),
            half: line[i].1,
            bend: soft(n, i, 28, bend),
        })
        .collect()
}
