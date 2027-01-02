//! What shining things mirror, fetched at the start, and how one sky becomes another.

use super::cubes;
use crate::beside::asset;
use bevy::prelude::*;

/// What shining things mirror: the evening, a storm or a night without its sunset, or an overcast day.
#[derive(Resource)]
pub struct Skies {
    pub fair: (Handle<Image>, Handle<Image>),
    pub grey: (Handle<Image>, Handle<Image>),
    pub dull: (Handle<Image>, Handle<Image>),
    /// What fair and dull are made of: the files are fetched once, as each time leaves a copy for good.
    raw: [(&'static [u8], &'static [u8]); 2],
    /// On the way from fair to dull, in so many `STEPS`.
    between: Option<Between>,
    /// What's mirrored now.
    shown: (Handle<Image>, Handle<Image>),
}

struct Between {
    step: u32,
    pair: (Handle<Image>, Handle<Image>),
    /// So many frames until it's on the graphics card for certain.
    waits: u8,
}

impl Skies {
    /// So fine that nobody sees the car's paint change from one to the next, and not in every frame,
    /// as each is worked out and sent to the card.
    const STEPS: f32 = 12.0;

    /// A new one is sent to the card in the next frame, and found there in the one after it.
    const WAITS: u8 = 3;

    /// What's mirrored on a fair day that's so `dull`, 0 to 1. A new step is only shown once it's on the
    /// card. In a frame without any sky to mirror, every material would have its shader made once more,
    /// without one: over 30 at once, and the picture stood still three times for half a second.
    pub fn by(&mut self, dull: f32, images: &mut Assets<Image>) -> (Handle<Image>, Handle<Image>) {
        let step = (dull * Self::STEPS).round();
        if step <= 0.0 || step >= Self::STEPS {
            self.between = None;
            let end = if step > 0.0 { &self.dull } else { &self.fair };
            self.shown = end.clone();
            return end.clone();
        }
        match &mut self.between {
            Some(now) if now.waits > 0 => now.waits -= 1,
            Some(now) if now.step == step as u32 => self.shown = now.pair.clone(),
            _ => {
                let [fair, grey] = self.raw;
                let share = step / Self::STEPS;
                let diffuse = cubes::between(fair.0, grey.0, share);
                let specular = cubes::between(fair.1, grey.1, share);
                self.between = Some(Between {
                    step: step as u32,
                    pair: pair(images, &diffuse, &specular),
                    waits: Self::WAITS,
                });
            }
        }
        self.shown.clone()
    }

    /// One is on its way, so `by` has to be asked again, even if the weather stays as it is.
    pub fn is_coming(&self) -> bool {
        self.between
            .as_ref()
            .is_some_and(|next| next.pair != self.shown)
    }
}

fn pair(
    images: &mut Assets<Image>,
    diffuse: &[u8],
    specular: &[u8],
) -> (Handle<Image>, Handle<Image>) {
    (
        images.add(cubes::cube(diffuse, 8, 1)),
        images.add(cubes::cube(specular, 64, 7)),
    )
}

/// The dull one is the race track's, and lies as that does: turned by so many radians round Y.
pub fn skies(images: &mut Assets<Image>, turned: f32) -> Skies {
    let fair = (asset!("sky_diffuse.bin"), asset!("sky_specular.bin"));
    let dull = (
        asset!("grey_sky_diffuse.bin"),
        asset!("grey_sky_specular.bin"),
    );
    let dull = if turned == 0.0 {
        dull
    } else {
        // Once in a game, so it may stay.
        let turn = |raw, size, levels| &*cubes::turned(raw, size, levels, turned).leak();
        (turn(dull.0, 8, 1), turn(dull.1, 64, 7))
    };
    let first = pair(images, fair.0, fair.1);
    Skies {
        fair: first.clone(),
        grey: pair(images, &cubes::grey(fair.0), &cubes::grey(fair.1)),
        dull: pair(images, dull.0, dull.1),
        raw: [fair, dull],
        between: None,
        shown: first,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_sky_waits_until_it_is_on_the_card() {
        let mut images = Assets::<Image>::default();
        let mut all = skies(&mut images, 0.0);
        let fair = all.fair.clone();
        for _ in 0..=Skies::WAITS {
            assert_eq!(all.by(0.5, &mut images), fair);
            assert!(all.is_coming());
        }
        let half = all.by(0.5, &mut images);
        assert!(half != fair && !all.is_coming());
        // The next one: until then it's the one before.
        for _ in 0..=Skies::WAITS {
            assert_eq!(all.by(0.6, &mut images), half);
        }
        assert!(all.by(0.6, &mut images) != half);
        // These two are always there.
        assert_eq!(all.by(1.0, &mut images), all.dull);
        assert_eq!(all.by(0.0, &mut images), fair);
    }
}
