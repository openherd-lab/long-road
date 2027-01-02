//! What the stand and the garages hide isn't drawn.
//!
//! Bevy leaves out what's beside the picture, but not what's behind something. On the start straight
//! that was most of the long road's land and woods, a hundred pieces of them. Only your eyes do without:
//! the mirrors and the shadows look from elsewhere. `?try=allhidden` draws it all, to compare.

use super::{behind, coming::Coming, pits, place::GARAGES, place::STAND, stand};
use crate::{
    camera::MainCamera,
    drive::Drive,
    world::{TheRoad, TheTrack},
};
use bevy::{
    camera::{
        primitives::Aabb,
        visibility::{NoFrustumCulling, VisibleEntities},
    },
    math::Affine3A,
    prelude::*,
};
use road::{Road, lap::yard::WALL};

/// From further off than this from both its ends a wall covers too little of the picture to ask.
const NEAR: f32 = 900.0;
/// Metres round a thing that count as its own: leaves sway.
const ROOM: f32 = 1.0;
/// The ground isn't quite even along a wall, so the screen ends a bit below its top.
const LOWER: f32 = 0.5;

/// A wall one can't see through, from one foot to the other and so high. What's lower than its foot is
/// behind the ground before it.
#[derive(Clone, Copy, Debug)]
pub struct Screen {
    feet: [Vec3; 2],
    high: f32,
}

/// What a screen hides from one place: whatever is on the inner side of all four.
struct Hidden([(Vec3, f32); 4]);

/// The stand's back wall, and the garages' front: behind that there's nothing but garages.
fn screens(road: &Road) -> [Screen; 2] {
    let screen = |(from, to): (f32, f32), lateral: f32, high: f32| Screen {
        feet: [from, to].map(|s| foot(road, s, lateral)),
        high: high - LOWER,
    };
    [
        screen(
            (STAND.from, STAND.to),
            -WALL.2,
            stand::last(behind::ROWS).1 + 7.2,
        ),
        screen((GARAGES.from, GARAGES.to), GARAGES.lateral, pits::TALL),
    ]
}

fn foot(road: &Road, s: f32, lateral: f32) -> Vec3 {
    let frame = road.at(s);
    let right = Vec3::new(frame.right.x, 0.0, frame.right.z).normalize();
    let at = frame.pos + right * lateral;
    at.with_y(road.height(at.x, at.z))
}

impl Screen {
    fn lies(self, at: Transform) -> Self {
        Self {
            feet: self.feet.map(|foot| at * foot),
            ..self
        }
    }

    /// What's behind it from here. Nothing, if it's far off or one stands in line with it.
    fn from(&self, eye: Vec3) -> Option<Hidden> {
        let [a, b] = self.feet;
        let out = (b - a).cross(Vec3::Y).normalize();
        let off = (eye - a).dot(out);
        if off.abs() < 1.0 || self.feet.iter().all(|foot| foot.distance(eye) > NEAR) {
            return None;
        }
        // Each goes through a place, and has `inside` on its inner side.
        let side = |normal: Vec3, through: Vec3, inside: Vec3| {
            let normal = normal.normalize();
            let normal = normal * (inside - through).dot(normal).signum();
            (normal, through.dot(normal))
        };
        let top = Vec3::Y * self.high;
        Some(Hidden([
            side(out, a, a - out * off),
            side((a - eye).cross(Vec3::Y), eye, b),
            side((b - eye).cross(Vec3::Y), eye, a),
            side(
                (a + top - eye).cross(b + top - eye),
                eye,
                a - Vec3::Y * 100.0,
            ),
        ]))
    }
}

impl Hidden {
    /// Whether nothing of this box can be seen.
    fn has(&self, aabb: &Aabb, at: &Affine3A) -> bool {
        let middle = at.transform_point3a(aabb.center);
        let sides = [0, 1, 2].map(|i| at.matrix3.col(i) * aabb.half_extents[i]);
        self.0.iter().all(|&(normal, from)| {
            let normal = normal.into();
            let reach: f32 = sides.iter().map(|s| s.dot(normal).abs()).sum();
            middle.dot(normal) - reach - ROOM > from
        })
    }
}

pub fn leave_out(
    eye: Single<(&GlobalTransform, &mut VisibleEntities), With<MainCamera>>,
    (world, track, drive): (Res<TheRoad>, Res<TheTrack>, Res<Drive>),
    coming: Option<Res<Coming>>,
    things: Query<(&Aabb, &GlobalTransform), Without<NoFrustumCulling>>,
    mut known: Local<Option<[Screen; 2]>>,
) {
    // Before they're put up they hide nothing.
    if !coming.is_some_and(|coming| coming.has_straight()) {
        return;
    }
    let screens = *known.get_or_insert_with(|| screens(&track.road));
    let lies = Transform::from_translation(world.0.began(drive.s)) * track.lies;
    let (eye, mut seen) = eye.into_inner();
    let eye = eye.translation();
    let hidden = screens.map(|screen| screen.lies(lies).from(eye));
    if hidden.iter().all(Option::is_none) {
        return;
    }
    for kind in seen.entities.values_mut() {
        kind.retain(|&thing| {
            things.get(thing).map_or(true, |(aabb, at)| {
                let at = at.affine();
                !hidden.iter().flatten().any(|hidden| hidden.has(aabb, &at))
            })
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ground goes up and down and the wall with it: nowhere does the screen stick out.
    #[test]
    fn a_screen_is_no_larger_than_its_wall() {
        let road = Road::track();
        let walls = [
            (STAND.from, STAND.to, -WALL.2),
            (GARAGES.from, GARAGES.to, GARAGES.lateral),
        ];
        for (screen, (from, to, lateral)) in screens(&road).into_iter().zip(walls) {
            for i in 0..=100 {
                let t = i as f32 / 100.0;
                let wall = foot(&road, from + (to - from) * t, lateral);
                let [a, b] = screen.feet;
                let mine = a.lerp(b, t);
                assert!(mine.y - LOWER <= wall.y, "{t}: {mine} over {wall}");
                assert!(
                    (mine - wall).with_y(0.0).length() < 0.5,
                    "{t}: {mine} beside {wall}"
                );
            }
        }
    }

    /// Small things all about, and the way the light takes from each to the eye.
    #[test]
    fn only_what_the_wall_covers_is_hidden() {
        let screen = Screen {
            feet: [Vec3::new(20.0, 0.0, 300.0), Vec3::new(20.0, 2.0, -300.0)],
            high: 12.0,
        };
        let small = Aabb::from_min_max(Vec3::splat(-0.5), Vec3::splat(0.5));
        let (mut hidden, mut covered) = (0, 0);
        for eye in [
            Vec3::new(0.0, 2.0, 0.0),
            Vec3::new(-5.0, 1.5, 290.0),
            Vec3::new(90.0, 30.0, -50.0),
        ] {
            let from = screen.from(eye).unwrap();
            for i in 0..8000 {
                let thing = Vec3::new(
                    (i % 20) as f32 * 50.0 - 480.0,
                    (i / 400) as f32 * 8.0,
                    (i / 20 % 20) as f32 * 100.0 - 950.0,
                );
                let t = (20.0 - eye.x) / (thing.x - eye.x);
                let on_it = eye.lerp(thing, t);
                let under = screen.high + (300.0 - on_it.z) / 300.0;
                let covers = (0.0..1.0).contains(&t) && on_it.z.abs() < 300.0 && on_it.y < under;
                let left_out = from.has(&small, &Affine3A::from_translation(thing));
                assert!(covers || !left_out, "{thing} can be seen from {eye}");
                hidden += usize::from(left_out);
                covered += usize::from(covers);
            }
        }
        assert!(hidden * 10 > covered * 9, "{hidden} of {covered}");
    }
}
