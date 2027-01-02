//! The wet road mirrors only what's near: the rest is never drawn for it.

use super::{Mirror, MirrorCamera, ROAD_SEES};
use bevy::{
    camera::{
        primitives::Aabb,
        visibility::{NoFrustumCulling, VisibleEntities},
    },
    prelude::*,
};

/// Bevy doesn't look at how far a camera sees when it chooses what to draw. At the start of the race track
/// 147 of 178 things in the road's mirror, and seven of ten triangles, were too far off to matter.
pub fn only_what_is_near(
    mirror: Res<Mirror>,
    below: Single<(&GlobalTransform, &mut VisibleEntities), With<MirrorCamera>>,
    things: Query<(&Aabb, &GlobalTransform), Without<NoFrustumCulling>>,
) {
    if !mirror.plane.is_some_and(|plane| plane.road) {
        return;
    }
    let (eye, mut seen) = below.into_inner();
    let eye = eye.translation();
    for kind in seen.entities.values_mut() {
        kind.retain(|&thing| {
            things
                .get(thing)
                .map_or(true, |(aabb, at)| away(eye, aabb, at) < ROAD_SEES)
        });
    }
}

/// Metres from `eye` to the nearest spot of this box.
fn away(eye: Vec3, aabb: &Aabb, at: &GlobalTransform) -> f32 {
    let inside = at.affine().inverse().transform_point3(eye);
    let nearest = inside.clamp(aabb.min().into(), aabb.max().into());
    at.transform_point(nearest).distance(eye)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_thing_is_as_near_as_its_nearest_end() {
        let stand = Aabb::from_min_max(Vec3::new(-5.0, 0.0, -60.0), Vec3::new(5.0, 12.0, 60.0));
        let at = Transform::from_xyz(0.0, 0.0, -300.0).with_scale(Vec3::splat(2.0));
        let eye = Vec3::new(0.0, 1.0, 0.0);
        assert!((away(eye, &stand, &at.into()) - 180.0).abs() < 1e-3);
        assert_eq!(away(Vec3::new(1.0, 2.0, -250.0), &stand, &at.into()), 0.0);
    }
}
