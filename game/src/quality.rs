//! How much the picture may cost: `low` for phones and old laptops, `normal` for an ordinary laptop
//! at 60 frames a second, `high` and `ultra` for what a strong graphics card can do beyond that.
//! What each of them has is in `Quality::has`, and nowhere else.

use crate::shot::Shot;
use bevy::prelude::*;

/// The one that's set. It may change while somebody drives: `resource_changed::<Quality>` says when.
#[derive(Resource, Clone, Copy, Default, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Quality {
    Low,
    #[default]
    Normal,
    High,
    Ultra,
}

/// What a setting has. To add something demanding: a line here, one for each setting in
/// `Quality::has`, and a system that looks at it. Never anything one needs for playing: the same
/// road, cars and people are there in every setting.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Has {
    /// Pixels along each side of the sun's shadow map, how many maps there are, one behind the
    /// other, and how far the last one goes, metres.
    pub shadows: usize,
    pub maps: usize,
    pub shaded: f32,
    /// How much of a further map's width and height is used: `look/far_map.rs`.
    pub far_map: f32,
    /// Trees have all their branches so many times as far as in `Normal`. Below 1, their far
    /// pictures also turn from side to side in steps, which costs half as much: `look/far.wesl`.
    pub branches: f32,
    /// So many times as much grass grows.
    pub grass: f32,
    /// Near us it stands blade by blade: so many times as many as in `High`, or 0 for none.
    pub blades: f32,
    /// How large the image is that the lake mirrors its shore from, as a part of the window's width
    /// and height. 0: it mirrors only the sky.
    pub mirror: f32,
    /// Your car mirrors what stands round it, and one side of that is drawn anew every so many frames:
    /// `look/surroundings.rs`. 0: never, and it mirrors the sky over a guessed line of trees.
    pub round: u32,
    /// Four samples a pixel, or one and edges softened afterwards: `smooth_edges` in `look/sky.rs`.
    pub four_samples: bool,
}

impl Quality {
    pub const ALL: [Self; 4] = [Self::Low, Self::Normal, Self::High, Self::Ultra];

    pub fn has(self) -> Has {
        const NORMAL: Has = Has {
            shadows: 4096,
            maps: 1,
            shaded: 80.0,
            far_map: 1.0,
            branches: 1.0,
            grass: 0.85,
            blades: 0.55,
            mirror: 0.0,
            round: 2,
            four_samples: true,
        };
        let has = match self {
            Self::Low => Has {
                shadows: 2048,
                shaded: 60.0,
                branches: 0.7,
                grass: 0.85,
                round: 0,
                blades: 0.0,
                four_samples: false,
                ..NORMAL
            },
            Self::Normal => NORMAL,
            Self::High => Has {
                maps: 2,
                shaded: 160.0,
                far_map: 0.66,
                branches: 1.7,
                grass: 1.3,
                blades: 1.0,
                mirror: 0.35,
                ..NORMAL
            },
            Self::Ultra => Has {
                round: 1,
                maps: 3,
                shaded: 300.0,
                branches: 2.8,
                grass: 2.2,
                blades: 1.6,
                mirror: 1.0,
                ..NORMAL
            },
        };
        // The pit fence's fine grids would fall to pieces with one sample a pixel. Who drives there from
        // the long road keeps what the trip began with, as all shaders would be made anew.
        Has {
            four_samples: has.four_samples || crate::track::asked(),
            ..has
        }
    }

    /// Where so much of the race track's `grey` day is, 0 to 1. The track is measured against another
    /// game on a track like it, and draws what that one does: one map of the sun's shadow, and always a
    /// mirror in the wet road, half as wide as the picture. The mirror comes before the road is wet
    /// enough to show it, and the maps go when hardly any sun is left.
    pub fn at(self, grey: f32) -> Has {
        let has = self.has();
        Has {
            maps: if grey > 0.9 { 1 } else { has.maps },
            mirror: if grey > 0.0 && self != Self::Low {
                0.5
            } else {
                has.mirror
            },
            ..has
        }
    }

    /// As in `?quality=high` and `--quality high`.
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|one| format!("{one:?}").eq_ignore_ascii_case(name))
    }
}

pub struct QualityPlugin;

impl Plugin for QualityPlugin {
    fn build(&self, app: &mut App) {
        let shot = app.world().get_resource::<Shot>();
        let asked = shot.and_then(|shot| shot.quality);
        app.insert_resource(asked.unwrap_or_else(|| chosen().unwrap_or_default()))
            .add_systems(First, listen.run_if(not(resource_exists::<Shot>)));
    }
}

/// The page has the menu, and remembers what was chosen: `web/quality.js`.
fn listen(mut quality: ResMut<Quality>) {
    if let Some(chosen) = chosen() {
        quality.set_if_neq(chosen);
    }
}

fn chosen() -> Option<Quality> {
    Quality::ALL.get(page::quality()?).copied()
}

#[cfg(target_arch = "wasm32")]
mod page {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = longDetourQuality)]
        fn long_detour_quality() -> usize;
    }
    pub fn quality() -> Option<usize> {
        Some(long_detour_quality())
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod page {
    pub fn quality() -> Option<usize> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_has_its_name() {
        for one in Quality::ALL {
            assert_eq!(
                Quality::named(&format!("{one:?}").to_lowercase()),
                Some(one)
            );
        }
        assert_eq!(Quality::named("best"), None);
    }

    #[test]
    fn on_the_race_track_all_but_low_have_the_same_mirror() {
        for one in Quality::ALL {
            assert_eq!(one.at(0.0), one.has());
            let track = one.at(1.0);
            assert_eq!(track.maps, 1);
            assert_eq!(track.mirror > 0.0, one != Quality::Low);
        }
    }

    #[test]
    fn a_higher_one_never_has_less() {
        for pair in Quality::ALL.windows(2) {
            let [less, more] = [pair[0].has(), pair[1].has()];
            assert!(less.shadows <= more.shadows && less.maps <= more.maps);
            assert!(less.shaded <= more.shaded && less.branches <= more.branches);
            assert!(less.grass <= more.grass && less.mirror <= more.mirror);
            assert!(less.four_samples <= more.four_samples);
            // A tree with branches casts a shadow, so it has to stand within the map.
            assert!(less.branches * 53.0 < less.shaded && more.branches * 53.0 < more.shaded);
        }
    }
}
