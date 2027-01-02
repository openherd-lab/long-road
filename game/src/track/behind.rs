//! Behind the big stand: its other side, with ways in, stairs and kiosks, and the yard where visitors
//! park. It's where one arrives by road.

use super::{
    models::Model,
    pieces::{BAY, CONCRETE, PALE, SHADE, STEEL},
    place::{Row, What},
    shape::{Paint, Shape, unit},
    stand,
    surface::Stuff,
};
use bevy::math::{Vec3, vec3};
use road::lap::yard::{APRON, FENCE, GATE, OPEN, WALL, YARD};

/// The stand's rows, and how far from the track's middle its first one is.
pub const ROWS: u32 = 7;
pub const FRONT: f32 = -19.0;
const WIDE: f32 = FENCE - WALL.2;

/// The upper panels, and the kiosks' shutters.
const PANEL: Paint = [0.16, 0.25, 0.27];
const SHUTTERS: [Paint; 3] = [[0.3, 0.05, 0.03], [0.05, 0.12, 0.2], [0.34, 0.24, 0.05]];
const DARK: Paint = [0.008, 0.012, 0.014];
const PAVED: Paint = [0.075, 0.077, 0.08];
const LINES: Paint = [0.5, 0.5, 0.48];

/// How high the lower floor is, and the whole wall.
const FLOOR: f32 = 4.0;
fn top() -> f32 {
    stand::last(ROWS).1 + 7.2
}

/// All that's there, but the stand itself.
pub fn rows() -> Vec<Row> {
    let row = |what, from: f32, to: f32, out: f32| Row {
        what,
        from,
        to,
        lateral: -WALL.2 - out,
        end: -WALL.2 - out,
    };
    let mut rows = vec![
        row(What::Back, WALL.0, WALL.1, 0.0),
        row(What::Yard, YARD.0, YARD.1, 0.0),
    ];
    for end in [YARD.0, YARD.1] {
        rows.push(row(What::YardEnd, end, end, 0.0));
    }
    // A fence along it, open where one drives in.
    for (from, to) in [(YARD.0, GATE - OPEN), (GATE + OPEN, YARD.1)] {
        rows.push(row(What::Fence, from, to, WIDE));
        rows.push(row(What::Net, from, to, WIDE));
    }
    for (i, at) in [-96.0, -32.0, 32.0, 96.0].into_iter().enumerate() {
        rows.push(row(What::Brought(Model::Mast), at, at, 28.0));
        let guest = [Model::Motorhome, Model::PaleMotorhome][i % 2];
        rows.push(row(What::Brought(guest), at + 9.0, at + 9.0, 41.0));
    }
    rows
}

/// A bay of the stand's other side: x = 0 is its wall, and x points away from it.
pub fn back(number: u32) -> Shape {
    let mut out = Shape::default();
    let high = top();
    lower_floor(&mut out, number);
    // A balcony all along, with lamps under it.
    out.of(Stuff::Concrete)
        .block(vec3(0.0, FLOOR, 0.0), vec3(1.9, FLOOR + 0.35, BAY), PALE);
    out.of(Stuff::Lamp).block(
        vec3(0.7, FLOOR - 0.05, 2.6),
        vec3(0.95, FLOOR - 0.01, 5.4),
        [2.6, 2.5, 2.2],
    );
    out.of(Stuff::Sheet);
    for y in [0.45, 0.8, 1.15] {
        let rail = vec3(1.82, FLOOR + 0.35 + y, 0.0);
        out.wire(rail, rail + Vec3::Z * BAY, 0.05, STEEL);
    }
    // Over it panels, a row of windows, and the edge of the roof.
    let windows = (high - 3.4, high - 1.7);
    out.of(Stuff::Ribs).face(
        across(0.1, (FLOOR, windows.0), (0.0, BAY)),
        PANEL.map(|c| c * (0.9 + 0.2 * unit(number, 81))),
    );
    out.of(Stuff::Glass)
        .face(across(0.05, windows, (0.0, BAY)), DARK);
    out.of(Stuff::Sheet);
    for i in 1..5 {
        let z = i as f32 * BAY / 5.0;
        out.block(
            vec3(0.05, windows.0, z - 0.04),
            vec3(0.14, windows.1, z + 0.04),
            PALE,
        );
    }
    out.of(Stuff::Concrete).block(
        vec3(0.0, windows.1, 0.0),
        vec3(0.3, high, BAY),
        CONCRETE.map(|c| c * 1.6),
    );
    out.block(vec3(0.0, 0.0, -0.3), vec3(0.75, high, 0.3), PALE);
    if number % 8 == 3 {
        let at = |y: f32, z: f32| vec3(0.2, y, z);
        let name = [3, 2, 7][number as usize / 8 % 3];
        let (low, up) = (FLOOR + 1.9, FLOOR + 3.5);
        // Seen from the other side than the boards over the seats.
        out.board(
            [at(low, 7.2), at(low, 0.8), at(up, 0.8), at(up, 7.2)],
            name,
            1.6,
        );
    }
    if number % 8 == 6 {
        stairs(&mut out, high - 2.0);
    }
    out
}

/// Low concrete blocks across the yard's end, from the pavement to the fence.
pub fn yard_end() -> Shape {
    const LONG: f32 = 3.0;
    let mut out = Shape::default();
    for i in 0..14 {
        let x = 5.0 + i as f32 * LONG;
        let tone = 1.5 + 0.5 * unit(i, 84);
        let (from, to) = (vec3(x, -0.2, 0.0), vec3(x + LONG - 0.06, 0.25, 0.6));
        out.block(from, to, CONCRETE.map(|c| c * tone));
        let (from, to) = (vec3(x, 0.25, 0.18), vec3(x + LONG - 0.06, 0.85, 0.42));
        out.block(from, to, CONCRETE.map(|c| c * tone));
    }
    out
}

/// An upright face that looks away from the track.
fn across(x: f32, (y0, y1): (f32, f32), (z0, z1): (f32, f32)) -> [Vec3; 4] {
    [
        vec3(x, y0, z1),
        vec3(x, y0, z0),
        vec3(x, y1, z0),
        vec3(x, y1, z1),
    ]
}

/// A way in, a kiosk, or only a wall with a door.
fn lower_floor(out: &mut Shape, number: u32) {
    let grey = CONCRETE.map(|c| c * 1.3);
    out.of(Stuff::Concrete)
        .face(across(0.1, (0.0, FLOOR), (0.0, BAY)), grey);
    match number % 4 {
        1 => {
            out.of(Stuff::Glass)
                .face(across(0.13, (0.0, 3.1), (1.6, 6.4)), DARK);
            out.of(Stuff::Sheet);
            for z in [1.6, 4.0, 6.4] {
                out.block(vec3(0.1, 0.0, z - 0.06), vec3(0.24, 3.1, z + 0.06), PALE);
            }
            out.block(vec3(0.1, 3.1, 1.5), vec3(0.3, 3.3, 6.5), PALE);
        }
        3 => {
            let paint = SHUTTERS[number as usize / 4 % 3];
            out.of(Stuff::Shutter)
                .face(across(0.13, (1.05, 2.9), (1.2, 6.8)), paint);
            out.of(Stuff::Sheet)
                .block(vec3(0.1, 0.95, 1.1), vec3(0.6, 1.05, 6.9), PALE);
        }
        _ => {
            let z = 2.0 + 3.0 * unit(number, 82);
            out.of(Stuff::Sheet)
                .face(across(0.13, (0.0, 2.1), (z, z + 1.0)), SHADE);
        }
    }
}

/// A tower of stairs before the wall, with a slit of glass up its front.
fn stairs(out: &mut Shape, high: f32) {
    let (deep, z0, z1) = (4.2, 1.6, 6.8);
    out.of(Stuff::Concrete).block(
        vec3(0.0, 0.0, z0),
        vec3(deep, high, z1),
        CONCRETE.map(|c| c * 1.9),
    );
    out.block(
        vec3(0.0, high, z0 - 0.2),
        vec3(deep + 0.3, high + 0.25, z1 + 0.2),
        PALE,
    );
    out.of(Stuff::Glass)
        .face(across(deep + 0.03, (2.9, high - 0.6), (3.5, 4.9)), DARK);
    out.face(across(deep + 0.03, (0.0, 2.3), (3.3, 5.1)), DARK);
    out.of(Stuff::Sheet);
    for i in 1..4 {
        let y = 2.9 + i as f32 * (high - 3.5) / 4.0;
        out.block(
            vec3(deep, y - 0.06, 3.4),
            vec3(deep + 0.1, y + 0.06, 5.0),
            PALE,
        );
    }
}

/// A bay of the yard: a pavement along the wall, a way to drive, and two lines of places to park.
pub fn yard(number: u32) -> Shape {
    let mut out = Shape::default();
    let mut slab = |(x0, x1): (f32, f32), (z0, z1): (f32, f32), y: f32, paint: Paint| {
        let at = |x: f32, z: f32| vec3(x, y, z);
        out.face([at(x0, z0), at(x0, z1), at(x1, z1), at(x1, z0)], paint);
    };
    let bay = (0.0, BAY);
    let from_gate = YARD.0 + (number as f32 + 0.5) * BAY - GATE;
    let past = if from_gate.abs() < APRON.0 {
        APRON.1
    } else {
        0.5
    };
    slab((0.0, 5.0), bay, 0.06, CONCRETE);
    slab(
        (5.0, WIDE + past),
        bay,
        0.03,
        PAVED.map(|c| c * (0.95 + 0.1 * unit(number, 83))),
    );
    // Nobody parks in the way from the gate.
    if from_gate.abs() > 9.0 {
        for (x0, x1) in [(14.0, 19.0), (19.0, 24.0), (38.0, 46.0)] {
            for i in 0..3 {
                let z = i as f32 * BAY / 3.0;
                slab((x0, x1), (z, z + 0.1), 0.035, LINES);
            }
        }
        slab((18.95, 19.05), bay, 0.036, LINES);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The road knows where the wall is without knowing the stand.
    #[test]
    fn the_wall_is_where_the_stand_ends() {
        let wall = -FRONT + stand::last(ROWS).0 + 5.0;
        assert!((wall - WALL.2).abs() < 0.01, "{wall}");
    }
}
