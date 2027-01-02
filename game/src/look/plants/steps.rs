//! Reads a plant's model as `tools/steps.py` writes it: whole numbers, and of each only how far it is
//! from the one before. So it's a third as large to download as plain numbers.

/// What is known of a corner: where it is, which way it looks, its place on the picture and how
/// shaded it is (or a wood's colour), and how much it sways.
pub type Corner = [f32; 10];

/// How many steps there are from the least to the most of each.
const MOST: [u16; 10] = [65535, 65535, 65535, 255, 255, 255, 65535, 65535, 255, 255];

pub struct Steps<'a>(pub &'a [u8]);

impl<'a> Steps<'a> {
    pub fn floats<const N: usize>(&mut self) -> [f32; N] {
        std::array::from_fn(|_| f32::from_le_bytes(self.four()))
    }

    fn four(&mut self) -> [u8; 4] {
        self.many(4).try_into().unwrap()
    }

    fn many(&mut self, n: usize) -> &'a [u8] {
        let (a, b) = self.0.split_at(n);
        self.0 = b;
        a
    }

    /// `n` numbers: first the low half of each, then the high ones if they're that large.
    fn numbers(&mut self, n: usize, large: bool) -> impl Iterator<Item = u16> + use<'a> {
        let low = self.many(n);
        let high = if large { self.many(n) } else { &[] };
        (0..n).map(move |i| u16::from_le_bytes([low[i], high.get(i).copied().unwrap_or(0)]))
    }

    /// The leaves or the wood: its corners, and three of them for each triangle.
    pub fn part(&mut self) -> (Vec<Corner>, Vec<u32>) {
        let [corners, indices] = [(); 2].map(|()| u32::from_le_bytes(self.four()) as usize);
        let (least, most): (Corner, Corner) = (self.floats(), self.floats());
        let mut all = vec![[0.0; 10]; corners];
        for (k, &steps) in MOST.iter().enumerate() {
            let mut now = 0u16;
            for (corner, step) in all.iter_mut().zip(self.numbers(corners, steps > 255)) {
                now = now.wrapping_add(unfolded(step)) & steps;
                corner[k] = least[k] + f32::from(now) / f32::from(steps) * (most[k] - least[k]);
            }
        }
        // How far below the first corner nobody has used yet.
        let mut new = 0;
        let used = self.numbers(indices, true).map(|below| {
            let corner = new - u32::from(below);
            new = new.max(corner + 1);
            corner
        });
        let used = used.collect();
        (all, used)
    }
}

/// 0, 1, 2, 3, 4 stand for 0, -1, 1, -2, 2 and so on.
fn unfolded(step: u16) -> u16 {
    (step >> 1) ^ (step & 1).wrapping_neg()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_steps_go_both_ways() {
        let steps = [0, 1, 2, 3, 4, 65535].map(unfolded);
        assert_eq!(steps.map(|step| step as i16), [0, -1, 1, -2, 2, -32768]);
    }

    #[test]
    fn every_triangle_has_its_corners() {
        let mut pine = Steps(include_bytes!("../../../assets/plants/pine.bin"));
        let [tall, ..] = pine.floats::<7>();
        for _ in 0..2 {
            let (corners, used) = pine.part();
            assert_eq!(used.len() % 3, 0);
            assert_eq!(used.iter().max(), Some(&(corners.len() as u32 - 1)));
            let top = corners.iter().map(|corner| corner[1]).fold(0.0, f32::max);
            assert!(top <= tall * 1.01 && top > tall * 0.8, "{top} of {tall}");
        }
        assert!(pine.0.is_empty());
    }
}
