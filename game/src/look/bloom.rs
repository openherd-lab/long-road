//! What glows in the picture. On a fair evening a share of everything bright does; on the race track's
//! grey day only lamps do, or a share of the whole bright sky would lie on everything beside it and
//! nothing would be black. On the way from one to the other each fades before the next one comes.

use crate::{camera::MainCamera, drive::Drive};
use bevy::{
    post_process::bloom::{Bloom, BloomPrefilter},
    prelude::*,
};

const MUCH: f32 = 0.06;
/// How steeply it dips round the middle: whole up to 0.44, and again from 0.56 on. Without any glow a rear
/// lamp is white, so it's short.
const STEEP: f32 = 8.0;

/// Where it's so `grey`, 0 to 1. Halfway there's none, so nobody sees one kind become the other.
pub fn at(grey: f32) -> Bloom {
    let intensity = MUCH * ((1.0 - 2.0 * grey).abs() * STEEP).min(1.0);
    if grey < 0.5 {
        return Bloom {
            intensity,
            ..Bloom::NATURAL
        };
    }
    Bloom {
        intensity,
        prefilter: BloomPrefilter {
            threshold: 5.0,
            threshold_softness: 0.3,
        },
        ..Bloom::OLD_SCHOOL
    }
}

pub fn follow(
    drive: Res<Drive>,
    mut bloom: Single<&mut Bloom, With<MainCamera>>,
    mut last: Local<Option<f32>>,
) {
    let grey = drive.grey();
    if last.replace(grey) != Some(grey) {
        **bloom = at(grey);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_changes_its_kind_where_there_is_none() {
        let (evening, rain) = (at(0.0), at(1.0));
        assert_eq!((evening.intensity, rain.intensity), (MUCH, MUCH));
        assert!(evening.composite_mode != rain.composite_mode);
        let (before, after) = (at(0.4999), at(0.5));
        assert!(before.composite_mode == evening.composite_mode && before.intensity < 0.001);
        assert_eq!((at(0.4).intensity, at(0.6).intensity), (MUCH, MUCH));
        assert!(after.composite_mode == rain.composite_mode && after.intensity == 0.0);
    }
}
