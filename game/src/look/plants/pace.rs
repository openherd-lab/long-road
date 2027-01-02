//! How long a stretch a tree needs to become its far picture: as long as we cover in half a second.
//!
//! It was always the same twelve metres, and whoever stopped in the middle of them saw both for as long
//! as they stood there: a fir, and around it the dotted outline of another.

use bevy::prelude::*;

/// Seconds a tree takes at a steady pace.
const TAKES: f32 = 0.5;
/// Seconds in which the pace follows the camera: a sudden stop doesn't change every tree at once.
const FOLLOWS: f32 = 0.25;
/// Nobody goes faster, metres a second: that's a jump to another place.
const JUMP: f32 = 200.0;

/// How fast the camera goes.
#[derive(Default)]
pub struct Pace {
    eye: Option<Vec3>,
    speed: f32,
}

impl Pace {
    /// The stretch in metres, now that the camera is at `eye`, `seconds` after the last time.
    pub fn over(&mut self, eye: Vec3, seconds: f32) -> f32 {
        let last = self.eye.replace(eye).unwrap_or(eye);
        if seconds > 0.0 {
            let speed = last.distance(eye) / seconds;
            if speed < JUMP {
                self.speed += (speed - self.speed) * (1.0 - (-seconds / FOLLOWS).exp());
            }
        }
        self.speed * TAKES
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 1.0 / 60.0;

    fn goes(pace: &mut Pace, from: f32, speed: f32, seconds: f32) -> f32 {
        let mut over = 0.0;
        for i in 1..=(seconds / FRAME) as i32 {
            over = pace.over(Vec3::Z * (from + speed * FRAME * i as f32), FRAME);
        }
        over
    }

    #[test]
    fn who_stops_sees_each_tree_once() {
        let mut pace = Pace::default();
        let driving = goes(&mut pace, 0.0, 20.0, 3.0);
        assert!((driving - 10.0).abs() < 0.1, "{driving}");
        let braked = goes(&mut pace, 60.0, 0.0, 0.1);
        assert!(braked > 5.0, "every tree would change at once: {braked}");
        let standing = goes(&mut pace, 60.0, 0.0, 1.5);
        assert!(standing < 0.1, "{standing}");
    }

    #[test]
    fn a_jump_is_no_pace() {
        let mut pace = Pace::default();
        pace.over(Vec3::ZERO, FRAME);
        assert_eq!(pace.over(Vec3::X * 900.0, FRAME), 0.0);
    }
}
