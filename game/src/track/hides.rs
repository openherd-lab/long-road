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
    math::{Affine3A, Vec3Swizzles},
    prelude::*,
};
use road::{Road, lap::yard::WALL};

/// From further off than this a wall covers too little of the picture to ask.
const NEAR: f32 = 400.0;
/// Metres round a thing that count as its own: leaves sway, and a screen is straight from foot to foot.
const ROOM: f32 = 1.0;
/// In so many pieces a screen follows its wall, round the bend at the end of the straight too.
const PIECES: usize = 16;
/// Seen from close by, a wall can go on nearly from behind you to straight ahead. Half a round and more
/// has no inside.
const WIDEST: f32 = 3.1;

/// A wall one can't see through: its feet, and how high it is. What's lower than they are is behind the
/// ground before it.
pub struct Screen {
    feet: Vec<Vec3>,
    high: f32,
}

/// The inner side of a plane: a normal, and how far along it that begins.
#[derive(Clone, Copy)]
struct Side(Vec3, f32);

/// One piece of a screen, seen from one place.
struct Piece {
    /// Between these two it is.
    beside: [Side; 2],
    /// Behind it, and under its top.
    covered: [Side; 2],
}

/// What a screen hides from one place.
struct Hidden {
    ends: [Side; 2],
    pieces: Vec<Piece>,
}

/// The stand's back wall, and the garages' front: behind that there's nothing but garages.
fn screens(road: &Road) -> [Screen; 2] {
    let high = stand::last(behind::ROWS).1 + 7.2;
    [
        Screen::new(road, (STAND.from, STAND.to), -WALL.2, high),
        Screen::new(
            road,
            (GARAGES.from, GARAGES.to),
            GARAGES.lateral,
            pits::TALL,
        ),
    ]
}

fn foot(road: &Road, s: f32, lateral: f32) -> Vec3 {
    let frame = road.at(s);
    let right = Vec3::new(frame.right.x, 0.0, frame.right.z).normalize();
    let at = frame.pos + right * lateral;
    at.with_y(road.height(at.x, at.z))
}

impl Side {
    /// Through this place, and `inside` is on its inner side.
    fn new(normal: Vec3, through: Vec3, inside: Vec3) -> Self {
        let normal = normal.normalize();
        let normal = normal * (inside - through).dot(normal).signum();
        Self(normal, through.dot(normal))
    }
}

impl Screen {
    fn new(road: &Road, (from, to): (f32, f32), lateral: f32, high: f32) -> Self {
        let at = |i: usize| from + (to - from) * i as f32 / PIECES as f32;
        Self {
            feet: (0..=PIECES).map(|i| foot(road, at(i), lateral)).collect(),
            high,
        }
    }

    /// What's behind it from here, when it `lies` there. Nothing, if it's far off or one stands in line
    /// with it.
    fn hides(&self, eye: Vec3, lies: Transform) -> Option<Hidden> {
        let mut feet: Vec<Vec3> = self.feet.iter().map(|&foot| lies * foot).collect();
        if feet.iter().all(|foot| foot.distance(eye) > NEAR) {
            return None;
        }
        let angle = |a: Vec3, b: Vec3| (a - eye).xz().angle_to((b - eye).xz());
        let wide = |feet: &[Vec3]| feet.windows(2).map(|ab| angle(ab[0], ab[1])).sum::<f32>();
        while wide(&feet).abs() > WIDEST {
            // Its further end is the smaller one to do without.
            if feet[0].distance(eye) > feet[feet.len() - 1].distance(eye) {
                feet.remove(0);
            } else {
                feet.pop();
            }
        }
        // All of it turns the same way round the eye, or some of it is seen from its end.
        let round = wide(&feet).signum();
        if feet.len() < 2 || feet.windows(2).any(|ab| angle(ab[0], ab[1]) * round < 1e-4) {
            return None;
        }
        let beside = |at: Vec3, inside: Vec3| Side::new((at - eye).cross(Vec3::Y), eye, inside);
        let pieces = feet.windows(2).map(|ab| {
            let [a, b] = [ab[0], ab[1]];
            let top = Vec3::Y * self.high;
            let under = (a + top - eye).cross(b + top - eye);
            Piece {
                beside: [beside(a, b), beside(b, a)],
                covered: [
                    Side::new((b - a).cross(Vec3::Y), a, a * 2.0 - eye),
                    Side::new(under, eye, a - Vec3::Y * 1000.0),
                ],
            }
        });
        let pieces: Vec<Piece> = pieces.collect();
        Some(Hidden {
            ends: [pieces[0].beside[0], pieces[pieces.len() - 1].beside[1]],
            pieces,
        })
    }
}

impl Hidden {
    /// Whether nothing of this box can be seen.
    fn has(&self, aabb: &Aabb, at: &Affine3A) -> bool {
        let middle = at.transform_point3a(aabb.center);
        let sides = [0, 1, 2].map(|i| at.matrix3.col(i) * aabb.half_extents[i]);
        // How far its middle is inside, and how far it goes to both sides of that.
        let lies = |side: &Side| {
            let normal = side.0.into();
            let reach: f32 = sides.iter().map(|s| s.dot(normal).abs()).sum();
            (middle.dot(normal) - side.1, reach + ROOM)
        };
        let inside = |side: &Side| {
            let (deep, reach) = lies(side);
            deep > reach
        };
        let outside = |side: &Side| {
            let (deep, reach) = lies(side);
            deep < -reach
        };
        self.ends.iter().all(inside)
            && self
                .pieces
                .iter()
                .all(|piece| piece.beside.iter().any(outside) || piece.covered.iter().all(inside))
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
    let screens = known.get_or_insert_with(|| screens(&track.road));
    let lies = Transform::from_translation(world.0.began(drive.s)) * track.lies;
    let (eye, mut seen) = eye.into_inner();
    let eye = eye.translation();
    let hidden = screens.each_ref().map(|screen| screen.hides(eye, lies));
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

    /// The wall goes up and down with the ground, and round a bend: nowhere does the screen leave it.
    #[test]
    fn a_screen_is_where_its_wall_is() {
        let road = Road::track();
        let walls = [
            (STAND.from, STAND.to, -WALL.2),
            (GARAGES.from, GARAGES.to, GARAGES.lateral),
        ];
        for (screen, (from, to, lateral)) in screens(&road).into_iter().zip(walls) {
            for i in 0..333 {
                let t = i as f32 / 333.0;
                let wall = foot(&road, from + (to - from) * t, lateral);
                let at = t * PIECES as f32;
                let mine = screen.feet[at as usize].lerp(screen.feet[at as usize + 1], at.fract());
                assert!((mine.y - wall.y).abs() < 0.3, "{t}: {mine}, not {wall}");
                let off = (mine - wall).xz().length();
                assert!(off < 0.8, "{t}: {off} beside it");
            }
        }
    }

    /// Small things all about, and the way the light takes from each to the eye.
    #[test]
    fn only_what_the_wall_covers_is_hidden() {
        let road = Road::track();
        let small = Aabb::from_min_max(Vec3::splat(-0.5), Vec3::splat(0.5));
        for screen in screens(&road) {
            let (mut hidden, mut covered) = (0, 0);
            for (s, lateral, up) in [
                (10.0, 0.0, 2.0),
                (-300.0, -4.0, 1.5),
                (150.0, 3.0, 2.5),
                (320.0, 0.0, 2.0),
                (4900.0, 0.0, 2.0),
                (0.0, -90.0, 2.0),
                (40.0, 8.0, 40.0),
            ] {
                let eye = foot(&road, s, lateral) + Vec3::Y * up;
                let from = screen.hides(eye, Transform::IDENTITY);
                for i in 0..8000 {
                    let (x, y, z) = (i % 20, i / 400, i / 20 % 20);
                    let thing = Vec3::new(x as f32 - 9.7, y as f32 * 0.1, z as f32 - 9.3) * 80.0;
                    let covers = screen.feet.windows(2).any(|ab| {
                        let (a, b) = (ab[0], ab[1]);
                        let out = (b - a).cross(Vec3::Y);
                        let t = (a - eye).dot(out) / (thing - eye).dot(out);
                        let on_it = eye.lerp(thing, t);
                        let along =
                            (on_it - a).xz().dot((b - a).xz()) / (b - a).xz().length_squared();
                        let top = a.y + (b.y - a.y) * along + screen.high;
                        (0.0..1.0).contains(&t) && (0.0..=1.0).contains(&along) && on_it.y < top
                    });
                    let at = Affine3A::from_translation(thing);
                    let left_out = from.as_ref().is_some_and(|from| from.has(&small, &at));
                    assert!(covers || !left_out, "{thing} can be seen from {eye}");
                    hidden += usize::from(left_out);
                    covered += usize::from(covers);
                }
            }
            println!("{hidden} of {covered} covered are left out");
            assert!(hidden * 10 > covered * 8, "{hidden} of {covered}");
        }
    }
}
