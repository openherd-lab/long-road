//! What the map in the menu is drawn from: `cargo run --example atlas -- FOLDER`. Nobody paints it, so
//! a new mile is on it by itself. `web/map.js` reads both files.

use glam::{Quat, Vec2, Vec3, Vec3Swizzles};
use road::{
    Along, Kind, MILE, Road, Way,
    lap::wood::{APART, Tree, dice, grows, on_side_road, spot},
};
use std::{fmt::Write, fs, io, path::Path};

/// Metres to a cell of the land, and how much of it there is round the roads: to both sides, and along.
/// So it's about as wide as a screen.
const CELL: f32 = 10.0;
const ROUND: Vec2 = Vec2::new(900.0, 480.0);
/// Metres between two points of a road.
const STEP: f32 = 10.0;
/// How far past the lap its trees go.
const PAST: f32 = 260.0;

fn main() -> io::Result<()> {
    let folder = std::env::args().nth(1).unwrap_or_else(|| ".".into());
    let world = Road::world();
    let roads = [Way::Long, Way::Side, Way::Lap].map(|way| (way, line(&world, way)));
    let all = roads.iter().flat_map(|(_, points)| points);
    let (low, high) = all.fold((Vec2::MAX, Vec2::MIN), |(low, high), p| {
        (low.min(*p), high.max(*p))
    });
    let low = ((low - ROUND) / CELL).floor() * CELL;
    let size = ((high + ROUND - low) / CELL).ceil().as_uvec2();

    fs::create_dir_all(&folder)?;
    let folder = Path::new(&folder);
    fs::write(folder.join("land.bin"), land(&world, low, (size.x, size.y)))?;
    let roads = roads.map(|(way, points)| {
        let points: Vec<_> = points
            .iter()
            .map(|p| format!("[{:.1},{:.1}]", p.x, p.y))
            .collect();
        format!("\"{}\":[{}]", name(way), points.join(","))
    });
    let words = format!(
        "{{\"low\":[{},{}],\"size\":[{},{}],\"cell\":{CELL},\"step\":{STEP},\n\"roads\":{{{}}},\n\"places\":[{}]}}\n",
        low.x,
        low.y,
        size.x,
        size.y,
        roads.join(",\n"),
        places(&world)
    );
    fs::write(folder.join("world.json"), words)
}

fn name(way: Way) -> &'static str {
    match way {
        Way::Long => "long",
        Way::Side => "side",
        Way::Lap => "lap",
    }
}

/// Every `STEP` metres of a road, in the first round of the miles.
fn line(world: &Road, way: Way) -> Vec<Vec2> {
    let long = match way {
        Way::Long => Some(world.len() as f32 * MILE),
        Way::Side => world.side_length(),
        Way::Lap => world.lap_length(),
    };
    let many = (long.unwrap_or(0.0) / STEP) as u32;
    (0..=many)
        .map(|i| world.on(way, i as f32 * STEP).pos.xz())
        .collect()
}

/// Row by row, four bytes a cell: how high it is, in tenths of a metre, how much it's under trees, and
/// how far out of the water: 128 is the shore, and each metre 8. Each number is how much more it is than
/// the one before in its row: packed, that's less than half.
fn land(world: &Road, low: Vec2, (wide, deep): (u32, u32)) -> Vec<u8> {
    let trees = woods(world, low, (wide as usize, deep as usize));
    let mut out = Vec::new();
    for j in 0..deep {
        let mut before = (0i16, 0u8, 0u8);
        for i in 0..wide {
            let p = low + Vec2::new(i as f32, j as f32) * CELL;
            let y = world.height(p.x, p.y);
            let water = world.placed(world.index_of(p.y)).water();
            let high = (y * 10.0) as i16;
            let under = trees[(j * wide + i) as usize];
            out.extend(high.wrapping_sub(before.0).to_le_bytes());
            out.push(under.wrapping_sub(before.1));
            let out_of = water.map_or(255, |water| ((y - water) * 8.0 + 128.0) as u8);
            out.push(out_of.wrapping_sub(before.2));
            before = (high, under, out_of);
        }
    }
    out
}

/// How many trees stand round each cell, 255 for a thick wood.
fn woods(world: &Road, low: Vec2, (wide, deep): (usize, usize)) -> Vec<u8> {
    const REACH: i32 = 2;
    let mut sums = vec![0.0f32; wide * deep];
    for tree in beside_the_road(world)
        .into_iter()
        .chain(beside_the_lap(world))
    {
        let at = (tree - low) / CELL;
        let cell = at.round().as_ivec2();
        for j in cell.y - REACH..=cell.y + REACH {
            for i in cell.x - REACH..=cell.x + REACH {
                if i < 0 || j < 0 || i >= wide as i32 || j >= deep as i32 {
                    continue;
                }
                let far = at.distance(Vec2::new(i as f32, j as f32));
                sums[j as usize * wide + i as usize] += (1.0 - far / 2.5).max(0.0);
            }
        }
    }
    sums.iter()
        .map(|sum| (sum * 80.0).min(255.0) as u8)
        .collect()
}

fn beside_the_road(world: &Road) -> Vec<Vec2> {
    let miles = (0..world.len() as i64).map(|mile| world.placed(mile));
    let trees = miles.flat_map(|placed| {
        let trees = placed.props().iter();
        let trees = trees.filter(|prop| matches!(prop.kind, Kind::Pine | Kind::Broadleaf));
        trees
            .map(|tree| (tree.pos + placed.origin).xz())
            .collect::<Vec<_>>()
    });
    trees.collect()
}

/// Those round the race track, as the game plants them.
fn beside_the_lap(world: &Road) -> Vec<Vec2> {
    let track = Road::track();
    let Some((at, turned)) = world.lap_lies() else {
        return vec![];
    };
    let turned = Quat::from_rotation_y(turned);
    let length = track.lap().map_or(0.0, |lap| lap.length());
    let points = (0..(length / STEP) as i32).map(|i| track.at(i as f32 * STEP).pos.xz());
    let (from, to) = points.fold((Vec2::MAX, Vec2::MIN), |(low, high), p| {
        (low.min(p - PAST), high.max(p + PAST))
    });
    let (from, to) = ((from / APART).as_ivec2(), (to / APART).as_ivec2());
    let spots = (from.x..to.x).flat_map(|i| (from.y..to.y).map(move |j| (i, j)));
    spots
        .filter_map(|(i, j)| {
            let p = spot(i, j);
            let (tree, _) = grows(&track, p, dice(i, j))?;
            let there = at + turned * Vec3::new(p.x, 0.0, p.y);
            let tall = !matches!(tree, Tree::Bush | Tree::LowBush);
            (tall && !on_side_road(world, there)).then_some(there.xz())
        })
        .collect()
}

/// What one would tell a friend to go and see, each with the road it's on and how far along.
fn places(world: &Road) -> String {
    let mut found: Vec<(&str, Vec3)> = vec![];
    for mile in 0..world.len() as i64 {
        let placed = world.placed(mile);
        for prop in placed.props() {
            match prop.kind {
                Kind::Lighthouse => found.push(("Lighthouse", prop.pos + placed.origin)),
                Kind::Cafe => found.push(("Café", prop.pos + placed.origin)),
                _ => {}
            }
        }
        let barns = placed
            .rows()
            .into_iter()
            .filter(|row| row.along == Along::Barn);
        found.extend(barns.map(|row| ("Barn", row.points[0] + placed.origin)));
    }
    let mut out = String::new();
    for (name, p) in found {
        let (at, _) = world.nearest(p.x, p.z);
        let _ = write!(
            out,
            "{{\"name\":\"{name}\",\"x\":{:.0},\"z\":{:.0},\"way\":\"long\",\"at\":{at:.0}}},",
            p.x, p.z
        );
    }
    let start = world.on(Way::Lap, 0.0).pos;
    let _ = write!(
        out,
        "{{\"name\":\"Race track\",\"x\":{:.0},\"z\":{:.0},\"way\":\"lap\",\"at\":0}}",
        start.x, start.z
    );
    out
}
