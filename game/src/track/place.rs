//! What stands beside the race track, from which metre to which: one list, and the meshes made of it.

use super::{
    across, around, balloon, behind,
    light::Cuts,
    models::{Model, Models},
    pieces, pits,
    shape::Shape,
    signs, stand,
    surface::Surfaces,
};
use crate::look::NOT_MIRRORED;
use bevy::{camera::visibility::RenderLayers, light::NotShadowCaster, prelude::*};
use road::Road;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum What {
    Rail,
    Fence,
    /// The wire of the fence, which one looks through.
    Net,
    /// So many rows of seats.
    Stand(u32),
    Garages,
    /// Its other side, and the yard before that.
    Back,
    Yard,
    YardEnd,
    PitWall,
    /// The ground from there to the garages.
    PitLane,
    /// These stand alone. The first two reach so many metres across the track.
    Gantry(f32),
    Flags(f32),
    Tower,
    /// Lamps on a long arm over the track, and coloured cloths on the rail.
    Arm,
    Banners,
    /// A low concrete wall, some of it red.
    Wall,
    /// Old tyres in front of the rail, red and white by turns.
    Tyres,
    Hoarding,
    /// Steps with rows of seats, under the open sky.
    Terrace,
    /// A hot-air balloon, its basket so many metres up.
    Balloon(f32),
    /// What people brought with them.
    Brought(Model),
}

/// Something from `from` to `to`, metres along, its front so far to the right of the middle.
#[derive(Clone, Copy, Debug)]
pub struct Row {
    pub what: What,
    pub from: f32,
    pub to: f32,
    pub lateral: f32,
    /// And at its far end.
    pub end: f32,
}

const fn row(what: What, from: f32, to: f32, lateral: f32) -> Row {
    Row {
        what,
        from,
        to,
        lateral,
        end: lateral,
    }
}

const fn one(what: What, at: f32, lateral: f32) -> Row {
    row(what, at, at, lateral)
}

/// What hides all that's behind it: see `hides.rs`.
pub const STAND: Row = row(What::Stand(behind::ROWS), -328.0, 336.0, behind::FRONT);
pub const GARAGES: Row = row(What::Garages, -320.0, 144.0, 23.0);

/// The start and finish straight. The start line is at 0.
pub const STRAIGHT: &[Row] = &[
    row(What::Rail, -440.0, 340.0, -12.0),
    row(What::Fence, -440.0, 340.0, -12.5),
    row(What::Net, -440.0, 340.0, -12.5),
    STAND,
    row(What::PitLane, -320.0, 264.0, 10.0),
    row(What::PitWall, -320.0, 264.0, 10.0),
    GARAGES,
    row(What::Rail, 264.0, 344.0, 13.0),
    row(What::Fence, 264.0, 344.0, 13.5),
    row(What::Net, 264.0, 344.0, 13.5),
    one(What::Gantry(21.0), 3.0, 10.6),
    one(What::Flags(21.0), 26.0, 10.6),
    one(What::Flags(21.0), 74.0, 10.6),
    one(What::Arm, 205.0, 10.6),
    row(What::Banners, 30.0, 62.0, -11.8),
    one(What::Tower, 148.0, 16.5),
];

/// Metres of track whose things are joined into one mesh: long enough for few draws, short enough
/// that what's behind you isn't drawn.
pub const STRETCH: f32 = 120.0;
/// From before the start line to a lap's end, 5,144 metres.
const STRETCHES: std::ops::Range<i32> = -4..41;

/// What's put together and drawn as one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Which {
    /// What begins on one stretch: all that's solid, or what one looks through.
    Solid(i32),
    Open(i32),
    /// The stand across the end of the straight.
    Across,
    /// One sees them from further off than anything else.
    Balloons,
}

/// All of them, and about where they are.
pub fn all(road: &Road) -> Vec<(Which, Vec3)> {
    let middle = |stretch: i32| road.at((stretch as f32 + 0.5) * STRETCH).pos;
    let stretches =
        STRETCHES.flat_map(|i| [Which::Solid(i), Which::Open(i)].map(|w| (w, middle(i))));
    let others = [(Which::Across, middle(3)), (Which::Balloons, middle(0))];
    stretches.chain(others).collect()
}

/// What they're made from.
pub struct Stock {
    rows: Vec<Row>,
    models: Models,
    cuts: Cuts,
}

impl Stock {
    pub fn new(road: &Road) -> Self {
        let rows = STRAIGHT
            .iter()
            .copied()
            .chain(around::rows(road))
            .chain(behind::rows());
        Self {
            rows: rows.collect(),
            models: Models::load(),
            cuts: Cuts::default(),
        }
    }
}

/// One of them, being put together bit by bit.
pub struct Building {
    which: Which,
    rows: Vec<Row>,
    /// Which row, which of its pieces and where: the last comes first.
    todo: Vec<(usize, u32, f32)>,
    /// The row that's being put up.
    row: Option<usize>,
    origin: Vec3,
    shape: Shape,
}

impl Building {
    pub fn new(stock: &Stock, road: &Road, which: Which) -> Self {
        let (low, high) = match which {
            Which::Solid(i) | Which::Open(i) => (i as f32 * STRETCH, (i + 1) as f32 * STRETCH),
            Which::Across => (0.0, 0.0),
            Which::Balloons => (
                STRETCHES.start as f32 * STRETCH,
                STRETCHES.end as f32 * STRETCH,
            ),
        };
        let wanted = |row: &&Row| match which {
            Which::Solid(_) => !matches!(row.what, What::Net | What::Balloon(_)),
            Which::Open(_) => row.what == What::Net,
            Which::Across => false,
            Which::Balloons => matches!(row.what, What::Balloon(_)),
        };
        let near = |row: &&Row| row.from < high && row.to >= low;
        let rows: Vec<Row> = stock
            .rows
            .iter()
            .filter(wanted)
            .filter(near)
            .copied()
            .collect();
        let each = rows.iter().enumerate();
        let mut todo: Vec<_> = each
            .flat_map(|(i, row)| row.within(low, high).map(move |(number, s)| (i, number, s)))
            .collect();
        let mut origin = road.at((low + high) * 0.5).pos;
        if which == Which::Across {
            todo = (0..across::BAYS).map(|bay| (0, bay, 0.0)).collect();
            origin = across::origin(road);
        }
        todo.reverse();
        Self {
            which,
            rows,
            todo,
            row: None,
            origin,
            shape: Shape::default(),
        }
    }

    /// Puts up one more piece, and says whether that was the last.
    pub fn step(&mut self, stock: &mut Stock, road: &Road) -> bool {
        match self.todo.pop() {
            Some((_, bay, _)) if self.which == Which::Across => {
                across::bay(&mut self.shape, road, bay, &mut stock.cuts);
            }
            Some(next) => self.put(stock, road, next),
            None => {}
        }
        self.todo.is_empty()
    }

    fn put(&mut self, stock: &mut Stock, road: &Road, (at, number, s): (usize, u32, f32)) {
        let row = &self.rows[at];
        let long = (row.to - row.from).max(1.0);
        let lateral = |z: f32| row.lateral + (row.end - row.lateral) * (s + z - row.from) / long;
        let piece = row.piece(number, &stock.models);
        if self.row != Some(at) {
            // Room for the whole row at once: growing bit by bit means copying all of it again and again.
            let more = self.todo.iter().rev().take_while(|next| next.0 == at);
            self.shape.reserve(&piece, more.count() + 1);
            self.row = Some(at);
        }
        self.shape.put(&piece, road, s, lateral, self.origin);
        let beside = self
            .rows
            .iter()
            .filter(|other| other.lateral * row.lateral > 0.0 && other.from <= s && other.to > s);
        let cut = stock.cuts.of(beside.map(|other| {
            (
                other.what,
                (other.lateral - row.lateral) * row.lateral.signum(),
            )
        }));
        let places = piece.places.iter().zip(&piece.normals);
        self.shape
            .opens
            .extend(places.map(|(at, normal)| match row.what {
                // Hardly any light gets under a lorry.
                What::Brought(_) => (0.25 + at.y * 0.7).min(1.0),
                _ => cut.open(at.truncate(), *normal),
            }));
    }
}

/// What's large and what's small, each by itself.
pub fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    surfaces: &Surfaces,
    building: Building,
    lies: Transform,
) -> Vec<Entity> {
    let open = matches!(building.which, Which::Open(_));
    let surface = if open {
        &surfaces.open
    } else {
        &surfaces.solid
    };
    let mut there = vec![];
    for (small, shape) in [false, true].into_iter().zip(building.shape.apart()) {
        if shape.triangles() == 0 {
            continue;
        }
        let mut stood = commands.spawn((
            Mesh3d(meshes.add(shape.mesh())),
            MeshMaterial3d(surface.clone()),
            lies * Transform::from_translation(building.origin),
        ));
        if open || small {
            stood.insert(NotShadowCaster);
        }
        if small {
            stood.insert(RenderLayers::layer(NOT_MIRRORED));
        }
        there.push(stood.id());
    }
    there
}

impl Row {
    fn step(&self) -> f32 {
        match self.what {
            What::Rail | What::Fence | What::Net | What::Wall | What::Tyres | What::Terrace => {
                pieces::LENGTH
            }
            _ => pieces::BAY,
        }
    }

    fn piece(&self, number: u32, models: &Models) -> Shape {
        match self.what {
            What::Rail => pieces::rail(number),
            What::Fence => pieces::fence(),
            What::Net => pieces::net(),
            What::Stand(rows) => stand::stand(rows, [3.2, 3.2, 3.2], number),
            What::Garages => pits::garage(number),
            What::Back => behind::back(number),
            What::Yard => behind::yard(number),
            What::YardEnd => behind::yard_end(),
            What::PitWall => pits::pit_wall(number),
            What::PitLane => pits::pit_lane(),
            What::Gantry(across) => pieces::gantry(across),
            What::Flags(across) => pieces::flags(across),
            What::Tower => pieces::tower(),
            What::Arm => signs::arm(),
            What::Banners => signs::banners(number),
            What::Wall => around::wall(number),
            What::Tyres => around::tyres(number),
            What::Terrace => around::terrace(number),
            What::Hoarding => around::hoarding(number),
            What::Balloon(up) => balloon::balloon(up, number),
            What::Brought(model) => models.get(model).clone(),
        }
    }

    /// Where its pieces begin that belong to the stretch between `low` and `high`.
    fn within(&self, low: f32, high: f32) -> impl Iterator<Item = (u32, f32)> {
        let many = (((self.to - self.from) / self.step()).round() as u32).max(1);
        let all = (0..many).map(|i| (i, self.from + i as f32 * self.step()));
        all.filter(move |&(_, s)| s >= low && s < high)
            // Alone in its row, it goes by where it stands.
            .map(move |(i, s)| {
                (
                    if many == 1 {
                        (s / self.step()) as u32
                    } else {
                        i
                    },
                    s,
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No piece is lost or doubled between two stretches, and nothing stands on the track. The pit
    /// lane's ground may reach under its edge.
    #[test]
    fn every_piece_once_and_none_in_the_way() {
        let road = Road::track();
        let mut stock = Stock::new(&road);
        let (mut found, mut small) = (0, 0);
        for (which, _) in all(&road) {
            if which == Which::Across {
                continue;
            }
            let mut building = Building::new(&stock, &road, which);
            while !building.step(&mut stock, &road) {}
            let Building { origin, shape, .. } = building;
            found += shape.triangles();
            let parts = shape.apart().map(|part| part.triangles());
            small += parts[1];
            assert_eq!(parts[0] + parts[1], shape.triangles());
            for p in shape.places.iter().map(|p| *p + origin) {
                let (s, lateral) = road.nearest(p.x, p.z);
                let frame = road.at(s);
                let over = !(0.1..4.0).contains(&(p.y - road.height(p.x, p.z)));
                assert!(
                    over || lateral.abs() > frame.half_width,
                    "{p} is in the way at {s}, {lateral} to the side"
                );
            }
        }
        let each = |row: &Row| {
            let pieces = row.within(f32::MIN, f32::MAX);
            pieces
                .map(|(number, _)| row.piece(number, &stock.models).triangles())
                .sum::<usize>()
        };
        assert_eq!(found, stock.rows.iter().map(each).sum::<usize>());
        println!("{found} triangles, {small} of them small");
    }
}
