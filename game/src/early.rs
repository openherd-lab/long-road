//! What isn't there when the game starts, such as rain or a train, is drawn once early, empty or out
//! of sight, so that its shader is ready before it first comes and no picture is late. But not in the
//! very first frames: the loading page waits for all that those draw (`web/pipelines.js`), and nobody
//! should wait for rain while the sun shines.

use crate::{shot::Shot, track};
use bevy::{
    diagnostic::FrameCount,
    ecs::system::SystemParam,
    prelude::*,
    render::{Extract, ExtractSchedule, RenderApp, render_resource::PipelineCache},
};
use std::time::Duration;

/// Each has its turn, one after the other: writing a shader keeps the processor for some
/// milliseconds, and all in one frame would be a hitch. A new thing gets a line here.
#[derive(Clone, Copy)]
pub enum Turn {
    /// The cars of the others, which may come along at once.
    Others,
    Rain,
    Splashes,
    /// Lightning and sparks.
    Glow,
    Marks,
    Glass,
    Lamps,
    Birds,
    Fireworks,
    Train,
    Hitchhiker,
    Dog,
    Mirror,
    Fire,
}

impl Turn {
    /// Whether the race track has such a thing. What's only on the long road would get its shaders
    /// ready there for nothing, and some take 60 ms of one frame, just when you set off.
    fn on_the_track(self) -> bool {
        !matches!(
            self,
            Turn::Others | Turn::Fireworks | Turn::Train | Turn::Hitchhiker | Turn::Dog
        )
    }

    /// The frame in which its turn begins; never, if it doesn't come here.
    fn first(self, track: bool) -> Option<u32> {
        (!track || self.on_the_track()).then_some(FIRST + self as u32 * APART)
    }
}

/// The road shows some 20 frames after the start.
const FIRST: u32 = 40;
/// From one turn to the next.
const APART: u32 = 6;
/// So many frames are enough for the shader to be asked for.
const LONG: u32 = 30;

/// Once the road shows, a frame spends no more than this on new shaders, or on one if that takes
/// longer. The others wait for the next frame, and what needs them isn't in the picture until then.
const SPENDS: Duration = Duration::from_millis(2);

pub struct EarlyPlugin;

impl Plugin for EarlyPlugin {
    fn build(&self, app: &mut App) {
        if let Some(app) = app.get_sub_app_mut(RenderApp) {
            app.add_systems(ExtractSchedule, take_it_easy);
        }
    }
}

/// Pictures wait for all they need, so they come out the same each time.
fn take_it_easy(
    (frame, shot): (Extract<Res<FrameCount>>, Extract<Option<Res<Shot>>>),
    mut shaders: ResMut<PipelineCache>,
) {
    shaders.creation_budget = (frame.0 >= FIRST && shot.is_none()).then_some(SPENDS);
}

/// A system that draws such a thing asks this.
#[derive(SystemParam)]
pub struct Early<'w>(Res<'w, FrameCount>);

impl Early<'_> {
    /// Now is the time to be drawn, whether it's there or not.
    pub fn getting_ready(&self, turn: Turn) -> bool {
        self.first(turn)
            .is_some_and(|first| (first..first + LONG).contains(&self.0.0))
    }

    /// Its turn is still to come.
    pub fn waits(&self, turn: Turn) -> bool {
        self.first(turn).is_some_and(|first| self.0.0 < first)
    }

    /// The one frame in which that begins, and the one in which it's over.
    pub fn begins(&self, turn: Turn) -> bool {
        self.first(turn) == Some(self.0.0)
    }
    pub fn ends(&self, turn: Turn) -> bool {
        self.first(turn)
            .is_some_and(|first| self.0.0 == first + LONG)
    }

    fn first(&self, turn: Turn) -> Option<u32> {
        turn.first(track::is_alone())
    }

    /// The second frame: what the first has sent to the graphics card is there.
    pub fn second(&self) -> bool {
        self.0.0 == 1
    }

    /// The first moments of the game, when everything is put in its place.
    pub fn starts(&self) -> bool {
        self.0.0 < 2
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_track_waits_for_nothing_that_only_the_long_road_has() {
        for turn in [Turn::Others, Turn::Train, Turn::Hitchhiker, Turn::Dog] {
            assert!(turn.first(true).is_none() && turn.first(false).is_some());
        }
        for turn in [Turn::Rain, Turn::Marks, Turn::Mirror, Turn::Fire] {
            assert_eq!(turn.first(true), turn.first(false));
        }
    }
}
