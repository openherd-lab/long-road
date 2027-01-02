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

/// As `from_there` and `in_picture` in surroundings.wesl do it.
#[test]
fn paint_finds_a_thing_from_where_its_side_was_drawn() {
    let (was, ahead) = (Vec3::new(0.6, 0.0, -0.8), Vec3::new(0.8, 0.0, -0.6));
    let (from, at) = (Vec3::new(3.0, 1.0, 2.0), Vec3::new(5.0, 1.0, -1.0));
    let thing = Vec3::new(9.0, 2.0, 11.0);
    let drawn = Drawn {
        from: [(from, was); 6],
        last: None,
    };
    let was_ = drawn.seen_from(at, ahead)[0];
    let right = Vec3::new(-ahead.z, 0.0, ahead.x);
    let off = Vec2::new(
        (thing - at).dot(right) - was_.x,
        (thing - at).dot(ahead) - was_.y,
    );
    let way = Vec3::new(
        off.x * was_.z + off.y * was_.w,
        thing.y - at.y,
        off.y * was_.z - off.x * was_.w,
    );
    let (side, looked) = looked_up(way);
    let seen = towards(side, from, was)
        .to_matrix()
        .inverse()
        .transform_point3(thing);
    let on_it = Vec2::new(seen.x, -seen.y) / -seen.z;
    assert!(
        (on_it - looked).length() < 1e-3,
        "{side}: {on_it}, {looked}"
    );
}

#[test]
fn sides_are_drawn_from_a_little_ahead() {
    // 100 km/h in the normal setting: half of ten frames.
    let step = Vec3::X * (100.0 / 3.6 / 60.0);
    assert!((lead(0, step, 2).x - 2.31).abs() < 0.01);
    assert_eq!(lead(4, step, 2), Vec3::ZERO);
    let mut drawn = Drawn::default();
    assert_eq!(drawn.step(Vec3::ZERO), Some(Vec3::ZERO));
    assert_eq!(drawn.step(step), Some(step));
    assert_eq!(drawn.step(Vec3::X * 90.0), None, "put elsewhere");
}

#[test]
fn the_shader_knows_how_far_a_picture_reaches() {
    let shader = include_str!("../surroundings.wesl");
    assert!(shader.contains(&format!("const REACH: f32 = {REACH};")));
}
