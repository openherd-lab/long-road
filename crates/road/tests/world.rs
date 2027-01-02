//! The long road and the race track in one land. `cargo test -p road --test world -- --nocapture`

use glam::Vec2;
use road::{
    Road, Surface, Way,
    side::signs::{BEFORE, signs},
};

#[test]
fn the_lap_lies_in_the_land() {
    let (world, track) = (Road::world(), Road::track());
    for i in 0..2500 {
        let s = i as f32 * 2.0;
        let (here, alone) = (world.on(Way::Lap, s), track.at(s));
        for side in [-0.9, 0.0, 0.9] {
            let p = here.pos + here.right * here.half_width * side;
            let ground = world.ground(p.x, p.z);
            assert_eq!((ground.way, ground.surface), (Way::Lap, Surface::Asphalt));
            assert!(
                (ground.height - p.y).abs() < 0.06,
                "{s}: {}",
                ground.height - p.y
            );
            assert!((world.height(p.x, p.z) - p.y).abs() < 0.06);
            assert!(ground.normal.dot(here.up) > 0.9999, "{s}");
        }
        assert!((here.grade - alone.grade).abs() < 1e-6);
    }
}

/// The long road and its ditches are as they were, and the same again in the next round of the miles.
#[test]
fn the_long_road_stays_as_it_was() {
    let (world, before) = (Road::world(), Road::default());
    let end = before.len() as f32 * road::MILE;
    for i in 0..((end / 10.0) as i32) {
        for lateral in [-20.0, -4.0, 0.0, 3.0, 20.0] {
            let s = i as f32 * 10.0;
            // There the side road leaves it.
            if lateral == -20.0 && (2840.0..2900.0).contains(&s) {
                continue;
            }
            let p = before.beside(s, lateral);
            assert_eq!(world.ground(p.x, p.z).way, Way::Long);
            assert_eq!(world.height(p.x, p.z), before.height(p.x, p.z), "{s}");
        }
    }
    let round = before.at(end).pos - before.at(0.0).pos;
    let start = world.on(Way::Lap, 0.0).pos + round;
    assert!((world.height(start.x, start.z) - start.y).abs() < 0.1);
}

/// Who comes round the miles again finds the side road and the track there again.
#[test]
fn the_track_comes_again_with_the_miles() {
    let world = Road::world();
    let end = world.len() as f32 * road::MILE;
    let round = world.began(end * 2.0 + 100.0);
    assert_eq!(world.began(100.0), glam::Vec3::ZERO);
    assert_eq!(Road::track().began(4000.0), glam::Vec3::ZERO);
    assert_eq!(
        world.leaves_at(round.z - 2000.0),
        world.leaves_at(-2000.0).map(|s| s + end * 2.0)
    );
    for (way, s) in [(Way::Side, 900.0), (Way::Lap, 2600.0), (Way::Side, 3.0)] {
        let first = world.on(way, s).pos;
        let here = world.on_near(way, s, first.z + round.z).pos;
        assert!(here.distance(first + round) < 0.01);
        let (found, lateral) = world.nearest_on(way, here.x, here.z);
        assert!((found - s).abs() < 0.1 && lateral.abs() < 0.1, "{found}");
        assert!((world.height(here.x, here.z) - here.y).abs() < 0.2);
    }
}

/// No step where the two lands meet, and no slope a wood couldn't stand on.
#[test]
fn the_lands_meet_without_a_step() {
    let (world, before) = (Road::world(), Road::default());
    let (mut steep, mut moved, mut seam) = ((0.0f32, 0.0, 0.0), 0.0f32, vec![]);
    for i in -225..-15 {
        for j in 130..320 {
            let (x, z) = (i as f32 * 8.0, j as f32 * -8.0);
            let here = world.height(x, z);
            let slope = [(0.5, 0.0), (0.0, 0.5)]
                .map(|(dx, dz)| (world.height(x + dx, z + dz) - here).abs() * 2.0);
            let slope = slope[0].hypot(slope[1]);
            // The lap's own land has slopes of its own: see `tests/lap.rs`.
            let ground = world.ground(x, z);
            let own = ground.way == Way::Lap && ground.lateral.abs() < 120.0;
            if !own && here != before.height(x, z) {
                seam.push(slope);
                moved = moved.max((here - before.height(x, z)).abs());
                if slope > steep.0 {
                    steep = (slope, x, z);
                }
            }
        }
    }
    seam.sort_by(f32::total_cmp);
    println!(
        "{} places moved, by up to {moved:.0} m; slopes: half under {:.0} %, one in a hundred over {:.0} %, steepest {:.0} % at {:.0}, {:.0}",
        seam.len(),
        seam[seam.len() / 2] * 100.0,
        seam[seam.len() * 99 / 100] * 100.0,
        steep.0 * 100.0,
        steep.1,
        steep.2
    );
    assert!(steep.0 < 1.0);
}

/// Across the long road from where the side road leaves, the ditch stays a ditch.
#[test]
fn across_from_the_side_road_nothing_changes() {
    let (world, before) = (Road::world(), Road::default());
    for s in 2820..2920 {
        let frame = world.at(s as f32);
        for out in [4.5, 5.5, 7.0, 9.0, 14.0] {
            let p = frame.pos + frame.right * out;
            assert_eq!(world.height(p.x, p.z), before.height(p.x, p.z), "{s} {out}");
        }
    }
}

/// The side road is as good a road as the long one: no corner, no step, not too steep.
#[test]
fn the_side_road_goes_from_one_to_the_other() {
    let world = Road::world();
    let length = world.side_length().unwrap();
    let (mut steep, mut tight) = ((0.0f32, 0.0), (0.0f32, 0.0));
    for i in 20..length as i32 - 2 {
        let s = i as f32;
        let f = world.on(Way::Side, s);
        for side in [-0.9, 0.0, 0.9] {
            let p = f.pos + f.right * f.half_width * side;
            let ground = world.ground(p.x, p.z);
            assert_eq!(
                (ground.way, ground.surface),
                (Way::Side, Surface::Asphalt),
                "{s}"
            );
            assert!(
                (ground.height - p.y).abs() < 0.08,
                "{s}: {}",
                ground.height - p.y
            );
            assert!((ground.s - s).abs() < 0.5, "{s}: {}", ground.s);
        }
        if f.grade.abs() > steep.0 {
            steep = (f.grade.abs(), s);
        }
        if f.curvature.abs() > tight.0 {
            tight = (f.curvature.abs(), s);
        }
    }
    println!(
        "{length:.0} m, steepest {:.1} % at {:.0} m, tightest bend {:.0} m at {:.0} m",
        steep.0 * 100.0,
        steep.1,
        1.0 / tight.0,
        tight.1
    );
    assert!(steep.0 < 0.12 && tight.0 < 1.0 / 30.0);
    // It begins on the long road's asphalt, and a step along it is never a step up.
    let mut before = None;
    for i in 0..(length * 4.0) as i32 {
        let p = world.on(Way::Side, i as f32 * 0.25).pos;
        let y = world.height(p.x, p.z);
        assert!(
            (y - before.unwrap_or(y)).abs() < 0.06,
            "a step at {}",
            i as f32 * 0.25
        );
        before = Some(y);
    }
}

/// Nothing of the mile's stands on the new roads, and the rest stands on the ground.
#[test]
fn the_woods_make_room() {
    let (world, before) = (Road::world(), Road::default());
    let mut near = vec![];
    for i in 0..world.side_length().unwrap() as i32 {
        let p = world.on(Way::Side, i as f32).pos;
        world.solids_near(p.x, p.z, 4.0, &mut near);
        assert!(near.is_empty(), "{} things at {i} m", near.len());
    }
    let (mut gone, mut new, mut off) = (0, 0, 0.0f32);
    for index in 0..world.len() as i64 {
        let (now, then) = (world.placed(index), before.placed(index));
        let mut kept = 0;
        for prop in now.props() {
            let p = prop.pos + now.origin;
            let height = |road: &Road, y: f32| y - road.height(p.x, p.z);
            let was = then
                .props()
                .iter()
                .find(|q| q.pos.x == prop.pos.x && q.pos.z == prop.pos.z);
            kept += usize::from(was.is_some());
            let Some(was) = was else {
                // It belongs to the side road's woods.
                new += 1;
                off = off.max(height(&world, p.y).abs());
                continue;
            };
            if prop.pos.y != was.pos.y {
                let was = height(&before, was.pos.y + then.origin.y);
                off = off.max((height(&world, p.y) - was).abs());
            }
        }
        gone += then.props().len() - kept;
    }
    println!("{gone} things made room, {new} grow along the side road");
    assert!((800..5000).contains(&new), "{new} in the side road's woods");
    assert!(off < 0.01, "{off}");
}

/// Behind the stand one drives in at the gate, and nowhere else, and not through to the track.
#[test]
fn the_yard_has_one_way_in() {
    let (world, track) = (Road::world(), Road::track());
    for (road, way) in [(&world, Way::Lap), (&track, Way::Long)] {
        let mut near = vec![];
        let mut within = |s: f32, left: f32, reach: f32| {
            let f = road.on(way, s);
            let p = f.pos - f.right * left;
            road.solids_near(p.x, p.z, reach, &mut near);
            !near.is_empty()
        };
        for left in 32..100 {
            assert!(
                !within(0.0, left as f32, 1.5),
                "in the way from the gate, {left} m left"
            );
        }
        for s in -327..=335i32 {
            assert!(within(s as f32, 30.3, 0.1), "a hole in the stand at {s}");
            let fence = (-128..=128).contains(&s) && s.abs() >= 10;
            assert_eq!(within(s as f32, 77.3, 0.1), fence, "the fence at {s}");
        }
        for left in 31..78 {
            assert!(within(-128.0, left as f32, 0.1) && within(128.0, left as f32, 0.1));
        }
        // The rails are where they were.
        assert!(within(0.0, 12.0, 0.1) && !within(0.0, 8.0, 1.0));
    }
}

/// What the game lays by `lap_lies` is where the land thinks it is.
#[test]
fn the_lap_lies_where_it_says() {
    let (world, track) = (Road::world(), Road::track());
    let (there, turned) = world.lap_lies().unwrap();
    for s in (0..5100).step_by(50) {
        let (a, b) = (track.at(s as f32), world.on(Way::Lap, s as f32));
        let turn = glam::Quat::from_rotation_y(turned);
        assert!((turn * a.pos + there).distance(b.pos) < 0.01);
        assert!((turn * a.fwd).distance(b.fwd) < 0.001);
        assert!(world.off_strip(b.pos.x, b.pos.z).unwrap() < -5.0);
    }
    assert!(world.off_strip(0.0, 0.0).is_none() && track.off_strip(0.0, 0.0).is_none());
}

/// What grows beside a road goes by how far it is from that one.
#[test]
fn the_grass_beside_the_side_road_belongs_to_it() {
    let world = Road::world();
    for s in [300.0, 900.0, 1400.0, 1780.0] {
        let here = world.on(Way::Side, s);
        for lateral in [-10.0, -5.0, 5.0, 10.0] {
            let p = here.pos + here.right * lateral;
            let ground = world.ground(p.x, p.z);
            assert_eq!((ground.way, ground.surface), (Way::Side, Surface::Grass));
            assert!(
                (ground.lateral - lateral).abs() < 0.3,
                "{s}: {}",
                ground.lateral
            );
        }
    }
}

/// Both signs to the race track are in a car's way, and nothing else stands where they do.
#[test]
fn the_signs_are_solid() {
    let world = Road::world();
    for sign in signs(&world) {
        let p = sign.foot;
        let mut near = vec![];
        world.solids_near(p.x, p.z, 1.6, &mut near);
        assert_eq!(near.len(), 1, "{near:?}");
        assert!(near[0].distance(Vec2::new(p.x, p.z)) < 0.01);
        let (_, lateral) = world.nearest(p.x, p.z);
        assert!(lateral > 5.5, "it stands {lateral} m from the middle");
    }
    let along = |p: glam::Vec3| world.nearest(p.x, p.z).0;
    let [early, _] = signs(&world);
    let mouth = along(world.on(Way::Side, 0.0).pos);
    assert!((mouth - along(early.foot) - BEFORE).abs() < 1.0);
}

/// Who arrives by road goes from asphalt to asphalt, through the gate and into the yard behind the stand.
#[test]
fn the_yard_behind_the_gate_is_paved() {
    let world = Road::world();
    let end = world.side_length().unwrap();
    let gate = world.on(Way::Side, end);
    for along in -20..40 {
        for lateral in [-2.5, 0.0, 2.5] {
            let p = gate.pos + gate.fwd * along as f32 + gate.right * lateral;
            let ground = world.ground(p.x, p.z);
            assert_eq!(
                ground.surface,
                Surface::Asphalt,
                "{along} m past the gate, {lateral} to the side"
            );
        }
    }
    // Nor does the verge go on round the road's end, over the places to park.
    for lateral in [-24.0, -12.0, 12.0, 24.0] {
        let p = gate.pos + gate.fwd * 4.0 + gate.right * lateral;
        assert_eq!(world.ground(p.x, p.z).surface, Surface::Asphalt);
    }
}
