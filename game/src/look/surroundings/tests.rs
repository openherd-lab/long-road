use super::*;

/// Where on which side WebGPU looks for direction `r`, -1 to 1 to the right and down.
fn looked_up(r: Vec3) -> (usize, Vec2) {
    let a = r.abs();
    let (side, s, t, m) = if a.x >= a.y && a.x >= a.z {
        if r.x > 0.0 {
            (0, -r.z, -r.y, a.x)
        } else {
            (1, r.z, -r.y, a.x)
        }
    } else if a.y >= a.z {
        if r.y > 0.0 {
            (2, r.x, r.z, a.y)
        } else {
            (3, r.x, -r.z, a.y)
        }
    } else if r.z > 0.0 {
        (4, r.x, -r.y, a.z)
    } else {
        (5, -r.x, -r.y, a.z)
    };
    (side, Vec2::new(s, t) / m)
}

#[test]
fn paint_finds_a_thing_on_the_side_it_was_drawn_on() {
    let ahead = Vec3::new(0.6, 0.0, -0.8);
    for way in [
        Vec3::new(0.9, 0.2, -0.3),
        Vec3::new(-0.9, 0.3, 0.4),
        Vec3::new(0.2, 0.9, 0.3),
        Vec3::new(0.1, -0.2, -0.9),
        Vec3::new(0.3, 0.2, 0.9),
    ] {
        // As `seen` in surroundings.wesl does it.
        let right = Vec3::new(-ahead.z, 0.0, ahead.x);
        let (side, at) = looked_up(Vec3::new(way.dot(right), way.y, way.dot(ahead)));
        assert!(SIDES.contains(&side), "{side}");
        let seen = towards(side, Vec3::ZERO, ahead)
            .to_matrix()
            .inverse()
            .transform_vector3(way);
        assert!(seen.z < 0.0);
        let drawn = Vec2::new(seen.x, -seen.y) / -seen.z;
        assert!(
            (drawn - at).length() < 1e-3,
            "{way} on {side}: {drawn}, {at}"
        );
    }
}

/// As `from_car` in surroundings.wesl does it: the side and the place on it.
fn corrected(r: Vec3, ahead: Vec3, drawn: &[Vec4; 6]) -> (usize, Vec2) {
    let turned = |r: Vec3, a: Vec2| Vec3::new(r.xz().dot(Vec2::new(-a.y, a.x)), r.y, r.xz().dot(a));
    let now = turned(r, ahead.xz());
    let there = r / (now.x.abs() / 9.0).max(-r.y / HIGH).max(r.length() / 60.0);
    let seen = |side: usize| {
        let s = drawn[side];
        looked_up(turned(there - Vec3::new(s.x, 0.0, s.y), s.zw()))
    };
    let (side, _) = looked_up(now);
    let (other, at) = seen(side);
    if other == side {
        (side, at)
    } else {
        seen(other)
    }
}

/// A tree nine metres beside the road, from a car that drives past at 100 km/h and turns: on every
/// side it's where it was drawn, however old that side is.
#[test]
fn what_is_mirrored_moves_on_between_its_pictures() {
    let here = Vec3::new(40.0, 0.0, -70.0);
    for (turn, old) in [(0.0f32, 0.0f32), (0.0, 4.6), (0.1, 4.6), (-0.15, 2.0)] {
        let ahead = Vec3::NEG_Z;
        // The older a side, the farther back the car was.
        let sides: [Drawn; 6] = std::array::from_fn(|i| {
            let share = i as f32 / 5.0;
            Drawn {
                at: here - ahead * old * share,
                ahead: Quat::from_rotation_y(turn * share) * ahead,
            }
        });
        for along in [-20.0, -6.0, 0.0, 6.0, 20.0] {
            let tree = Vec3::new(9.0, 2.0, -along);
            let sent = sides.map(|side| side.from(here));
            let (side, at) = corrected(tree, ahead, &sent);
            let Drawn { at: from, ahead } = sides[side];
            let camera = towards(side, from, ahead).to_matrix().inverse();
            let seen = camera.transform_point3(here + tree);
            let was = Vec2::new(seen.x, -seen.y) / -seen.z;
            assert!(
                (was - at).length() < 1e-3,
                "{along} m on {side}: {was}, {at}"
            );
        }
    }
}
