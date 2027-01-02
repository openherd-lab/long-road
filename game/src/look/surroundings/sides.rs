//! Where each side of the cube was drawn, and when. The paint looks up what's round the car now in
//! pictures from some frames ago, when the car was metres further back: it takes these metres into
//! account. And it passes from one picture of a side to the next, so that no frame has a jump.

use super::SIDES;
use bevy::prelude::*;

/// Each side twice: the picture before this one stays until the next but one.
pub const PICTURES: usize = 2;
pub const LAYERS: usize = 6 * PICTURES;
/// Nobody gets so many metres further while the sides are drawn once but by a jump.
const JUMPS: f32 = 60.0;

#[derive(Clone, Copy)]
struct Drawn {
    from: Vec3,
    frame: u32,
}

#[derive(Default)]
pub struct Sides {
    drawn: [Option<Drawn>; LAYERS],
    /// So many have been drawn since the start or a jump.
    turn: usize,
    /// Goes on with every frame.
    frame: u32,
}

impl Sides {
    /// One frame later. Whether the car has jumped: then none of them is of any use.
    pub fn go_on(&mut self, at: Vec3) {
        self.frame = self.frame.wrapping_add(1);
        let mut all = self.drawn.iter().flatten();
        if all.any(|one| one.from.distance(at) > JUMPS) {
            self.forget();
        }
    }

    pub fn forget(&mut self) {
        (self.drawn, self.turn) = (default(), 0);
    }

    /// Whether each has been drawn once.
    pub fn are_there(&self) -> bool {
        self.turn >= SIDES.len()
    }

    /// Draws the next one from here: which side, and into which layer.
    pub fn next(&mut self, from: Vec3) -> (usize, usize) {
        let side = SIDES[self.turn % SIDES.len()];
        let layer = side + 6 * (self.turn / SIDES.len() % PICTURES);
        self.drawn[layer] = Some(Drawn {
            from,
            frame: self.frame,
        });
        self.turn += 1;
        (side, layer)
    }

    /// For surroundings.wesl: how far the car has come since each was drawn, and how much of it is
    /// seen, when a side is drawn `every` so many frames.
    pub fn told(&self, at: Vec3, every: u32) -> [Vec4; LAYERS] {
        let until = (every as usize * SIDES.len()) as f32;
        std::array::from_fn(|layer| {
            let Some(this) = self.drawn[layer] else {
                return Vec4::ZERO;
            };
            let old = |one: Drawn| self.frame.wrapping_sub(one.frame);
            let share = |one: Drawn| ((old(one) + 1) as f32 / until).min(1.0);
            let seen = match self.drawn[(layer + 6) % LAYERS] {
                None => 1.0,
                Some(other) if old(other) < old(this) => 1.0 - share(other),
                Some(_) => share(this),
            };
            (at - this.from).extend(seen)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// At 100 km/h no picture comes or goes in one frame, and each is looked up from where it was drawn.
    #[test]
    fn they_pass_into_one_another() {
        for every in [1, 2] {
            let (mut sides, mut before) = (Sides::default(), None::<[Vec4; LAYERS]>);
            for frame in 0..200u32 {
                let at = Vec3::NEG_Z * frame as f32 * 0.46;
                sides.go_on(at);
                let was_there = sides.are_there();
                if !was_there || frame % every == 0 {
                    sides.next(at);
                }
                let told = sides.told(at, every);
                for side in SIDES {
                    if was_there {
                        let (a, b) = (told[side], told[side + 6]);
                        assert!((a.w + b.w - 1.0).abs() < 1e-5, "{frame}: {a} {b}");
                        assert!(a.z <= 0.0 && a.z > -0.47 * 10.0 * every as f32, "{a}");
                    }
                    let Some(before) = before.filter(|_| frame > 12) else {
                        continue;
                    };
                    for layer in [side, side + 6] {
                        let step = (told[layer].w - before[layer].w).abs();
                        assert!(step < 0.21 / every as f32, "{frame}, {layer}: {step}");
                    }
                }
                before = Some(told);
            }
        }
    }

    #[test]
    fn after_a_jump_they_begin_anew() {
        let mut sides = Sides::default();
        for _ in 0..7 {
            sides.go_on(Vec3::ZERO);
            sides.next(Vec3::ZERO);
        }
        assert!(sides.are_there());
        sides.go_on(Vec3::X * 20.0);
        assert!(sides.are_there());
        sides.go_on(Vec3::X * 900.0);
        assert!(!sides.are_there());
        assert!(
            sides
                .told(Vec3::X * 900.0, 2)
                .iter()
                .all(|side| *side == Vec4::ZERO)
        );
    }
}
