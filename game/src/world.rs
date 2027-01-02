//! The road, for everyone: `Res<World>`.

use crate::drive::{Drive, DriveSet};
use bevy::prelude::*;
use car::Hit;
use road::Road;

#[derive(Resource, Default)]
pub struct TheRoad(pub Road);

impl TheRoad {
    /// How far the race track's grey sky is turned, in radians round Y: as far as the track, so that the
    /// same clouds stand over each of its bends wherever it lies.
    pub fn sky_turned(&self) -> f32 {
        self.0.lap_lies().map_or(0.0, |(_, turned)| turned)
    }
}

/// The race track by itself, in its own places, and where it lies in the world: what's laid and put up
/// along it is worked out there, and then moved.
#[derive(Resource)]
pub struct TheTrack {
    pub road: Road,
    pub lies: Transform,
}

impl TheTrack {
    /// It's all there is.
    pub fn alone() -> Self {
        Self {
            road: Road::track(),
            lies: Transform::IDENTITY,
        }
    }

    /// Where this world has it, if it does.
    pub fn beside(road: &Road) -> Option<Self> {
        let (at, turned) = road.lap_lies()?;
        Some(Self {
            road: road.track_beside()?,
            lies: Transform::from_translation(at).with_rotation(Quat::from_rotation_y(turned)),
        })
    }

    /// How much wider a square has to be for one that's turned like the world's to fit in.
    pub fn askew(&self) -> f32 {
        let (_, turned) = self.lies.rotation.to_axis_angle();
        turned.sin().abs() + turned.cos().abs()
    }

    pub fn is_alone(&self) -> bool {
        self.lies == Transform::IDENTITY
    }
}

/// Not on the race track, which has its own ground and nothing of what grows by the long road.
pub fn on_the_long_road(road: Res<TheRoad>) -> bool {
    road.0.lap().is_none()
}

/// It's there once in a round of the miles, and goes along to the one you're in.
#[derive(Component)]
pub struct ComesAgain;

/// How far it goes, when a new round begins. Far from all such things, so nobody sees it.
pub fn next_round(drive: Res<Drive>, road: Res<TheRoad>, mut last: Local<Vec3>) -> Option<Vec3> {
    let began = road.0.began(drive.s);
    let by = began - std::mem::replace(&mut *last, began);
    (by != Vec3::ZERO).then_some(by)
}

fn come_again(In(by): In<Option<Vec3>>, mut all: Query<&mut Transform, With<ComesAgain>>) {
    if let Some(by) = by {
        all.iter_mut().for_each(|mut at| at.translation += by);
    }
}

pub struct WorldPlugin;

impl Plugin for WorldPlugin {
    fn build(&self, app: &mut App) {
        // `?try=alone`: each place by itself, as it was before, to compare.
        let road = if crate::look::leaves_out("alone") {
            Road::default()
        } else {
            Road::world()
        };
        app.insert_resource(TheRoad(road))
            .add_systems(Update, next_round.pipe(come_again).after(DriveSet));
    }
}

/// The car feels the same ground that's drawn, and that the robot drives.
impl car::Ground for TheRoad {
    fn at(&self, x: f32, z: f32) -> Hit {
        robot::ground(&self.0, x, z)
    }

    fn solid(&self, centre: Vec3, radius: f32) -> Option<(Vec3, f32)> {
        robot::solid(&self.0, centre, radius)
    }

    fn water(&self, _x: f32, z: f32) -> Option<f32> {
        robot::water(&self.0, z)
    }
}
