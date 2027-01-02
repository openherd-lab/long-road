//! Pictures as graphics cards like to have them: BC7, a quarter of the size, which the card reads as it is.
//! So there's less to hand over at the start, less memory in use, and less to read for every picture drawn,
//! which is what a weaker computer is short of. Each four by four texels lie on a line between two colours.
//! Of BC7's eight ways to write that down two are used. The sixth is the quickest to find, and the best
//! where colours change softly. With the fifth, alpha goes its own way: our grounds keep in it how high
//! each grain lies, which has little to do with its colour.

mod apart;

/// How far along the line each of the sixteen steps is, of 64.
const STEPS: [i32; 16] = [0, 4, 9, 13, 17, 21, 26, 30, 34, 38, 43, 47, 51, 55, 60, 64];
/// The same of 1.
const ALONG: [f32; 16] = {
    let mut all = [0.0; 16];
    let mut i = 0;
    while i < 16 {
        all[i] = STEPS[i] as f32 / 64.0;
        i += 1;
    }
    all
};

type Texel = [f32; 4];
/// All sixteen reds first, then the greens, the blues and the alphas: so four are worked out at a time.
type Block = [[f32; 16]; 4];

/// Less than this nobody sees: what a block is off by, squared and summed over its 64 numbers.
const UNSEEN: f32 = 64.0;

/// How many bytes a picture has with so many sizes of it.
pub fn size_of(w: u32, h: u32, levels: u32, squeezed: bool) -> usize {
    let size = |level: u32| {
        let (w, h) = ((w >> level).max(1), (h >> level).max(1));
        (if squeezed {
            w.div_ceil(4) * h.div_ceil(4) * 16
        } else {
            w * h * 4
        }) as usize
    };
    (0..levels).map(size).sum()
}

/// A picture with its smaller copies behind it, as `with_mips` makes them, and the same squeezed.
pub fn squeeze(w: u32, h: u32, levels: u32, data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len() / 4 + 64);
    let (mut w, mut h, mut from) = (w as usize, h as usize, 0);
    for _ in 0..levels {
        let (texels, _) = data[from..from + w * h * 4].as_chunks::<4>();
        for y in (0..h).step_by(4) {
            // At the edge of the smallest the last texel stands for those that aren't there.
            let rows = [0, 1, 2, 3].map(|i| &texels[(y + i).min(h - 1) * w..][..w]);
            for x in (0..w).step_by(4) {
                out.extend(best(&gathered(rows, x)).to_le_bytes());
            }
        }
        from += w * h * 4;
        (w, h) = ((w / 2).max(1), (h / 2).max(1));
    }
    out
}

fn gathered(rows: [&[[u8; 4]]; 4], x: usize) -> Block {
    let mut block = [[0.0; 16]; 4];
    for (i, row) in rows.into_iter().enumerate() {
        let four = match row[x..].first_chunk::<4>() {
            Some(four) => *four,
            None => std::array::from_fn(|k| row[(x + k).min(row.len() - 1)]),
        };
        for (channel, block) in block.iter_mut().enumerate() {
            let part = &mut block.as_chunks_mut::<4>().0[i];
            *part = four.map(|texel| f32::from(texel[channel]));
        }
    }
    block
}

/// An end of the line as it's stored: seven bits each, and one that all four share.
#[derive(Clone, Copy)]
struct End {
    parts: [u8; 4],
    shared: u8,
}

impl End {
    fn near(wanted: Texel, opaque: bool) -> Self {
        let with = |shared: u8| {
            let parts =
                wanted.map(|v| ((v - f32::from(shared)) * 0.5 + 0.5).clamp(0.0, 127.0) as u8);
            let end = Self { parts, shared };
            let off = less(end.texel(), wanted);
            (end, dot(off, off))
        };
        let (odd, even) = (with(1), with(0));
        // Only with the shared bit is 255 possible, and what's solid has to stay so.
        if opaque || odd.1 <= even.1 {
            odd.0
        } else {
            even.0
        }
    }

    fn texel(self) -> Texel {
        self.parts.map(|v| f32::from(v << 1 | self.shared))
    }
}

/// One block, and as near as it gets.
fn best(block: &Block) -> u128 {
    let (together, missed) = together(block);
    // Most blocks have no alpha of their own.
    if missed < UNSEEN || block[3].iter().all(|&a| a == block[3][0]) {
        return together;
    }
    let (apart, misses) = apart::squeezed(block);
    if misses < missed { apart } else { together }
}

/// All four on one line, and how far off that is.
fn together(block: &Block) -> (u128, f32) {
    let opaque = block[3].iter().all(|&a| a == 255.0);
    let (from, to) = line(block);
    let ends = [from, to].map(|end| End::near(end, opaque));
    let (steps, missed) = nearest(block, ends);
    if missed < UNSEEN {
        return (written(ends, steps), missed);
    }
    // With the steps known, the best line through them is one sum away.
    let better = fitted(block, &steps, &ALONG).map(|end| End::near(end, opaque));
    let (closer, misses) = nearest(block, better);
    if misses < missed {
        (written(better, closer), misses)
    } else {
        (written(ends, steps), missed)
    }
}

fn dot(a: Texel, b: Texel) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3]
}

fn less(a: Texel, b: Texel) -> Texel {
    std::array::from_fn(|c| a[c] - b[c])
}

/// The sum of sixteen products, four at a time.
fn product(a: &[f32; 16], b: &[f32; 16]) -> f32 {
    let mut four = [0.0; 4];
    for (a, b) in a.as_chunks::<4>().0.iter().zip(b.as_chunks::<4>().0) {
        for c in 0..4 {
            four[c] += a[c] * b[c];
        }
    }
    (four[0] + four[1]) + (four[2] + four[3])
}

/// How far each texel lies along `way`, seen from `from`.
fn along(block: &Block, from: Texel, way: Texel) -> [f32; 16] {
    let mut all = [0.0; 16];
    for ((channel, from), way) in block.iter().zip(from).zip(way) {
        for (sum, v) in all.iter_mut().zip(channel) {
            *sum += (v - from) * way;
        }
    }
    all
}

/// The ends of the line along which the texels differ most.
fn line(block: &Block) -> (Texel, Texel) {
    let mean = block
        .each_ref()
        .map(|channel| product(channel, &[1.0 / 16.0; 16]));
    let mut off = *block;
    for (channel, mean) in off.iter_mut().zip(mean) {
        for v in channel {
            *v -= mean;
        }
    }
    // The part that differs most, and how the others go along with it. That's nearly the best line, and
    // `fitted` does the rest.
    let apart = off.each_ref().map(|channel| product(channel, channel));
    let widest = (0..4).fold(0, |w, c| if apart[c] > apart[w] { c } else { w });
    if apart[widest] < 1e-3 {
        return (mean, mean);
    }
    let way = off.each_ref().map(|channel| product(channel, &off[widest]));
    let one = 1.0 / dot(way, way).sqrt();
    let way = way.map(|v| v * one);
    let (mut low, mut high) = ([0.0_f32; 4], [0.0_f32; 4]);
    for four in along(&off, [0.0; 4], way).as_chunks::<4>().0 {
        for c in 0..4 {
            low[c] = if four[c] < low[c] { four[c] } else { low[c] };
            high[c] = if four[c] > high[c] { four[c] } else { high[c] };
        }
    }
    let low = low.into_iter().fold(0.0, f32::min);
    let high = high.into_iter().fold(0.0, f32::max);
    let at = |along: f32| std::array::from_fn(|c| mean[c] + way[c] * along);
    (at(low), at(high))
}

/// For each texel the step that's closest to it, and how far the block is from what would be drawn.
fn nearest(block: &Block, ends: [End; 2]) -> ([u8; 16], f32) {
    let [from, to] = ends.map(End::texel);
    let way = less(to, from);
    let scale = 15.0 / dot(way, way).max(1e-6);
    let steps = along(block, from, way).map(|t| (t * scale + 0.5).clamp(0.0, 15.0) as u8);
    let t = steps.map(|step| ALONG[usize::from(step & 15)]);
    let missed = (0..4).map(|c| {
        let d: [f32; 16] = std::array::from_fn(|i| from[c] + way[c] * t[i] - block[c][i]);
        product(&d, &d)
    });
    (steps, missed.sum())
}

/// The line that fits best when each texel stays on its step: least squares.
fn fitted(block: &Block, steps: &[u8; 16], along: &[f32]) -> [Texel; 2] {
    let t = steps.map(|step| along[usize::from(step)]);
    let s = t.map(|t| 1.0 - t);
    let (aa, ab, bb) = (product(&s, &s), product(&s, &t), product(&t, &t));
    let a = block.each_ref().map(|channel| product(channel, &s));
    let b = block.each_ref().map(|channel| product(channel, &t));
    let whole = aa * bb - ab * ab;
    if whole < 1e-4 {
        let mean = std::array::from_fn(|c| (a[c] + b[c]) * (1.0 / 16.0));
        return [mean, mean];
    }
    let one = 1.0 / whole;
    [
        std::array::from_fn(|c| (a[c] * bb - b[c] * ab) * one),
        std::array::from_fn(|c| (b[c] * aa - a[c] * ab) * one),
    ]
}

fn written(mut ends: [End; 2], mut steps: [u8; 16]) -> u128 {
    // The first step has only three bits: if it needs the fourth, the line is turned round.
    if steps[0] > 7 {
        ends.swap(0, 1);
        steps = steps.map(|step| 15 - step);
    }
    // In two halves: a browser has nothing for 128 bits at once.
    let (mut low, mut at) = (1u64 << 6, 7);
    for c in 0..4 {
        for end in ends {
            low |= u64::from(end.parts[c]) << at;
            at += 7;
        }
    }
    low |= u64::from(ends[0].shared) << 63;
    let mut high = u64::from(ends[1].shared) | u64::from(steps[0]) << 1;
    for (i, step) in steps.into_iter().enumerate().skip(1) {
        high |= u64::from(step) << (i * 4);
    }
    u128::from(high) << 64 | u128::from(low)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::with_mips;

    /// What the card makes of a block.
    fn drawn(bits: u128) -> [[u8; 4]; 16] {
        let get = |at: u32, many: u32| (bits >> at) as i32 & ((1 << many) - 1);
        if bits & 63 == 32 {
            return apart::drawn(get);
        }
        assert_eq!(bits & 127, 64, "the sixth way");
        let ends = [0, 1].map(|e: u32| {
            std::array::from_fn::<_, 4, _>(|c| {
                get(7 + c as u32 * 14 + e * 7, 7) << 1 | get(63 + e, 1)
            })
        });
        std::array::from_fn(|i| {
            let step = if i == 0 {
                get(65, 3)
            } else {
                get(64 + i as u32 * 4, 4)
            };
            let t = STEPS[step as usize];
            std::array::from_fn(|c| (((64 - t) * ends[0][c] + t * ends[1][c] + 32) >> 6) as u8)
        })
    }

    #[test]
    fn it_looks_the_same() {
        // Soft in all four, as most of a photograph is, and in no multiple of four at the end.
        let (w, h) = (64u32, 32u32);
        let data: Vec<u8> = (0..w * h)
            .flat_map(|i| {
                let (x, y) = (i % w, i / w);
                [x * 3, y * 7, 200 - x * 2, 255].map(|v| v as u8)
            })
            .collect();
        let whole = with_mips(w, h, data, true, 7);
        let blocks = squeeze(w, h, 7, &whole);
        assert_eq!(whole.len(), size_of(w, h, 7, false));
        assert_eq!(blocks.len(), size_of(w, h, 7, true));
        for (b, block) in blocks.as_chunks::<16>().0[..128].iter().enumerate() {
            let (x, y) = (b % 16 * 4, b / 16 * 4);
            for (i, seen) in drawn(u128::from_le_bytes(*block)).iter().enumerate() {
                let at = ((y + i / 4) * 64 + x + i % 4) * 4;
                for (a, b) in seen.iter().zip(&whole[at..at + 4]) {
                    assert!(a.abs_diff(*b) < 8, "{seen:?} {:?}", &whole[at..at + 4]);
                }
                assert_eq!(seen[3], 255, "solid stays solid");
            }
        }
    }

    #[test]
    fn alpha_may_go_its_own_way() {
        // Brighter to the right, and every other texel lies low.
        let texels: [Texel; 16] = std::array::from_fn(|i| {
            let light = 60.0 + (i % 4) as f32 * 30.0;
            [
                light,
                light,
                light * 0.5,
                if i % 2 == i / 4 % 2 { 40.0 } else { 220.0 },
            ]
        });
        let block = std::array::from_fn(|c| texels.map(|texel| texel[c]));
        let bits = best(&block);
        assert_eq!(bits & 63, 32, "the fifth way");
        for (seen, real) in drawn(bits).iter().flatten().zip(texels.iter().flatten()) {
            assert!((f32::from(*seen) - real).abs() < 4.0, "{seen} {real}");
        }
    }

    #[test]
    #[ignore = "looks at all pictures: cargo test --release -p unpack game -- --ignored --nocapture"]
    fn the_games_pictures() {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../game/assets");
        let mut files: Vec<_> = std::fs::read_dir(folder)
            .unwrap()
            .flatten()
            .map(|f| f.path())
            .collect();
        for folder in files.clone().iter().filter(|f| f.is_dir()) {
            files.extend(
                std::fs::read_dir(folder)
                    .unwrap()
                    .flatten()
                    .map(|f| f.path()),
            );
        }
        files.retain(|f| f.extension().is_some_and(|e| e == "webp"));
        files.sort();
        for file in files {
            let began = std::time::Instant::now();
            let (w, h, pixels) = crate::unpack(&std::fs::read(&file).unwrap());
            let opened = began.elapsed().as_millis();
            let began = std::time::Instant::now();
            let blocks = squeeze(w, h, 1, &pixels);
            let took = began.elapsed().as_millis();
            let (texels, _) = pixels.as_chunks::<4>();
            let mut off = [0f64; 4];
            for (b, block) in blocks.as_chunks::<16>().0.iter().enumerate() {
                let (x, y) = (b % (w as usize / 4) * 4, b / (w as usize / 4) * 4);
                for (i, seen) in drawn(u128::from_le_bytes(*block)).iter().enumerate() {
                    let real = texels[(y + i / 4) * w as usize + x + i % 4];
                    for c in 0..4 {
                        off[c] += (f64::from(seen[c]) - f64::from(real[c])).powi(2);
                    }
                }
            }
            let db = |e: f64, n: f64| 10.0 * (65025.0 / (e / n).max(1e-9)).log10();
            let n = f64::from(w * h);
            let clear = texels.iter().any(|t| t[3] < 255);
            println!(
                "{:40} {w:4}x{h:<4} open {opened:4} ms, squeeze {took:4} ms, rgb {:.1} dB, alpha {:.1}{}",
                file.strip_prefix(env!("CARGO_MANIFEST_DIR"))
                    .unwrap()
                    .display()
                    .to_string()
                    .replace("../../game/assets/", ""),
                db(off[0] + off[1] + off[2], n * 3.0),
                db(off[3], n),
                if clear { " see-through" } else { "" }
            );
        }
    }
}
