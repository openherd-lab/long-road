//! The race track. `cargo test -p road --test lap -- --nocapture` prints it.

use glam::Vec2;
use road::{Road, Surface, lap::yard::is_paved};

#[test]
fn it_closes_on_itself_without_a_corner() {
    let road = Road::track();
    let length = road.lap().unwrap().length();
    println!("{length:.1} m round");
    assert!((5000.0..5300.0).contains(&length));
    let (mut low, mut high, mut steep, mut tight) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    let mut turned = 0.0;
    for i in 0..(length * 2.0) as i32 {
        let s = i as f32 * 0.5;
        let (a, b) = (road.at(s), road.at(s + 0.5));
        assert!((a.pos.distance(b.pos) - 0.5).abs() < 0.03, "a gap at {s}");
        assert!(a.fwd.dot(b.fwd) > 0.998, "a corner at {s}");
        assert!(
            (a.half_width - b.half_width).abs() < 0.2,
            "a step in the edge at {s}"
        );
        assert!(a.half_width * a.curvature.abs() < 0.9, "it folds at {s}");
        (low, high) = (low.min(a.pos.y), high.max(a.pos.y));
        (steep, tight) = (steep.max(a.grade.abs()), tight.max(a.curvature.abs()));
        turned += a.curvature * 0.5;
    }
    println!(
        "from {low:.0} to {high:.0} m, {:.1} % at most, tightest {:.1} m, turned {:.0} degrees",
        steep * 100.0,
        1.0 / tight,
        turned.to_degrees()
    );
    assert!(steep < 0.13 && (1.0 / tight) > 11.0);
    assert!((turned.to_degrees() - 360.0).abs() < 4.0);
    assert!(road.at(-10.0).pos.distance(road.at(length - 10.0).pos) < 0.01);
}

#[test]
fn every_place_knows_where_on_the_lap_it_is() {
    let road = Road::track();
    let length = road.lap().unwrap().length();
    for i in 0..1700 {
        let s = i as f32 * 3.0 + 0.4;
        let frame = road.at(s);
        for side in [-0.99, -0.4, 0.0, 0.6, 0.99, 1.3] {
            let lateral = side * frame.half_width;
            let p = frame.pos + frame.right * lateral;
            let (found, right) = road.nearest(p.x, p.z);
            let off = (found - s).abs();
            assert!(off.min(length - off) < 0.3, "{s}, {lateral}: {found}");
            assert!((right - lateral).abs() < 0.1, "{s}, {lateral}: {right}");
            let ground = road.ground(p.x, p.z);
            assert!(
                (ground.height - p.y).abs() < 0.05,
                "{s}, {lateral}: {}",
                ground.height - p.y
            );
            let kerb = road.lap().unwrap().edges(s).kerb[0] > 0.1;
            // Beside the start straight the pit lane is paved too.
            let from_start = if s > length * 0.5 { s - length } else { s };
            let paved = side.abs() < 1.0 || is_paved(from_start, lateral);
            assert!(kerb || (ground.surface == Surface::Asphalt) == paved);
        }
    }
}

/// No step anywhere a car can get to, where one part of the lap hands over to another.
#[test]
fn the_land_has_no_steps() {
    let road = Road::track();
    let mut worst = (0.0f32, Vec2::ZERO);
    for i in -230..130 {
        for j in -120..290 {
            let (x, z) = (i as f32 * 4.0, j as f32 * 4.0);
            let step = (road.height(x + 0.2, z) - road.height(x, z)).abs() / 0.2;
            if step > worst.0 {
                worst = (step, Vec2::new(x, z));
            }
        }
    }
    println!("steepest: {:.2} at {}", worst.0, worst.1);
    assert!(worst.0 < 0.9);
}

/// Each bank is as high as it says, and has room: behind it no other part of the lap is nearer.
#[test]
fn banks_stand_where_there_is_room() {
    use road::lap::{BANKS, Bank, CREST};
    let road = Road::track();
    for bank in &BANKS {
        let side = bank.side.sign();
        assert!((Bank::up((bank.from + bank.to) * 0.5, CREST * side) - bank.high).abs() < 0.01);
        for s in (bank.from as i32..bank.to as i32).step_by(10) {
            let p = road.beside(s as f32, 104.0 * side);
            let (there, lateral) = road.nearest(p.x, p.z);
            let up = Bank::up(s as f32, CREST * side);
            assert!(
                up < 0.5
                    || ((there - s as f32).abs() < 2.0 && (lateral * side - 104.0).abs() < 1.0),
                "{s}: {there}, {lateral}"
            );
        }
    }
}

/// Room for the stand and the pits: as high as the track beside them.
#[test]
fn beside_the_start_it_is_level() {
    let road = Road::track();
    for i in -32..23 {
        let s = i as f32 * 10.0;
        for lateral in [-41.0, -20.0, 20.0, 49.0] {
            let up = road.beside(s, lateral).y - road.at(s).pos.y;
            assert!(up.abs() < 0.25, "{s}, {lateral}: {up}");
        }
    }
}

/// One feels it under the wheels, and nothing jumps.
#[test]
fn kerbs_rise_outwards() {
    let road = Road::track();
    let lap = road.lap().unwrap();
    let bend = (0..1000)
        .map(|i| i as f32 * 5.0)
        .find(|&s| lap.edges(s).kerb[1] > 1.29)
        .unwrap();
    let f = road.at(bend);
    let right = glam::Vec3::new(f.right.x, 0.0, f.right.z).normalize();
    let high = |out: f32| {
        let p = f.pos + right * (f.half_width + out);
        let level = f.pos.y - f.bank * (f.half_width + out);
        road.height(p.x, p.z) - level
    };
    println!("{bend}: {:.3} {:.3} {:.3}", high(0.0), high(1.3), high(1.7));
    assert!(high(0.0).abs() < 0.005 && (high(1.3) - 0.05).abs() < 0.008 && high(1.7).abs() < 0.008);
}

/// Rails and walls stand beside the asphalt all the way, and nowhere on it.
#[test]
fn only_its_edges_are_solid() {
    let road = Road::track();
    let lap = road.lap().unwrap();
    let (mut near, mut closed, mut most) = (vec![], [0, 0], 0);
    for i in 0..5140 {
        let f = road.at(i as f32);
        let right = glam::Vec3::new(f.right.x, 0.0, f.right.z).normalize();
        for lateral in [-1.0, -0.5, 0.0, 0.5, 1.0] {
            let p = f.pos + right * lateral * f.half_width;
            road.solids_near(p.x, p.z, 1.2, &mut near);
            assert!(near.is_empty(), "{i} m, {lateral}: {near:?}");
        }
        for side in [-1.0, 1.0] {
            let Some(lateral) = lap.barrier(i as f32, side) else {
                continue;
            };
            closed[usize::from(side > 0.0)] += 1;
            let p = f.pos + right * lateral;
            road.solids_near(p.x, p.z, 1.5, &mut near);
            // A gap begins or ends here.
            most += usize::from(near.is_empty());
        }
    }
    println!("closed along {closed:?} of 5140 m, {most} m of that without anything solid");
    assert!(closed[0] > 4000 && closed[1] > 4000 && most < 60);
}

/// Along a straight the rail stands further out, and a car that slides along it never meets a step.
#[test]
fn the_rail_drifts_outwards() {
    let road = Road::track();
    let lap = road.lap().unwrap();
    let length = lap.length() as i32;
    for side in [-1.0, 1.0] {
        let (mut wide, mut all, mut closes, mut opens) = (0, 0, (0.0f32, 0), (0.0f32, 0));
        for s in 350..length - 445 {
            let at = |s: i32| {
                let out = lap.barrier(s as f32, side)?.abs();
                Some(out - road.at(s as f32).half_width)
            };
            let (Some(a), Some(b)) = (at(s), at(s + 1)) else {
                continue;
            };
            // Further out it may go at once: only what comes nearer stands in one's way.
            if a - b > closes.0 {
                closes = (a - b, s);
            }
            if b - a > opens.0 {
                opens = (b - a, s);
            }
            all += 1;
            wide += i32::from(a > 13.0);
        }
        println!(
            "{side}: {wide} of {all} m wide, comes nearer by at most {closes:?}, goes out by {opens:?}"
        );
        assert!(wide > 1500 && closes.0 < 0.2, "{wide} {closes:?}");
    }
}
