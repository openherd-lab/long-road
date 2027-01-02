//! A race track: a road that closes on itself, where `s` counts from the start line and wraps round.
//! Its line, its width and the land come from `crates/road/lap/`, which says whose they are.

mod banks;
mod behind;
mod land;
mod line;
pub(crate) mod near;
mod strip;
mod walls;
pub mod wood;
pub mod yard;

use self::{
    land::Land,
    line::{even, measure, middle},
    near::Near,
    yard::{OPENS, YARDS},
};
use crate::{
    Frame, Ground, Solid, Surface,
    noise::{lerp, smoothstep},
};
use glam::{Vec2, Vec3};

pub use self::{
    banks::{BANKS, Bank, CREST},
    strip::BESIDE,
};

/// Level ground beside the asphalt, and the metres it then takes to become the land. Together less
/// than half the way to the nearest other part of the lap, so that two parts never meet in a step.
const LEVEL: f32 = 5.0;
const MEETS: f32 = 9.0;

/// Every metre or so.
#[derive(Clone, Copy, Default)]
struct Sample {
    /// x and z.
    at: Vec2,
    y: f32,
    heading: f32,
    /// The way it goes there, which takes longer to work out than to look up.
    way: Vec2,
    curvature: f32,
    grade: f32,
    half: f32,
    /// The bend as somebody sees it who builds its edges: the curvature, evened out.
    bend: f32,
}

/// As far as the lap has a say in the land beside the long road.
const PAST: f32 = 290.0;

/// What lies beside the asphalt, left and right.
#[derive(Clone, Copy, Debug)]
pub struct Edges {
    /// How wide the kerb is, metres; 0 on a straight.
    pub kerb: [f32; 2],
    /// How much of a bed of gravel there is, 0 to 1, from [`GRAVEL`] on: outside of bends.
    pub gravel: [f32; 2],
    /// What both come from: how the track bends there, evened out, 1/m, to the right.
    pub bend: f32,
}

/// A kerb's full width.
const KERB: f32 = 1.3;
/// It rises outwards, this high, and falls again behind. Each of its slabs, a metre long, stands out
/// a little before the next: a wheel on it hums. Metres.
const RISES: f32 = 0.05;
const FALLS: f32 = 0.3;
const HUMS: f32 = 0.004;
/// Behind it lie stones with holes for the grass, so many times as wide. As hard as the road.
const STONES: f32 = 3.5 / KERB;
/// Where a gravel bed begins and ends, metres past the asphalt.
pub const GRAVEL: (f32, f32) = (6.0, 24.0);

pub struct Lap {
    samples: Vec<Sample>,
    /// From one sample to the next, metres.
    step: f32,
    land: Land,
    near: Near,
    /// How much further out than elsewhere the rail stands, left and right.
    wider: Vec<[f32; 2]>,
    walls: Vec<[Option<Solid>; 2]>,
    behind: behind::Behind,
    strip: std::sync::OnceLock<Vec<[f32; 2]>>,
}

impl Lap {
    pub fn new() -> Self {
        let (line, step) = even(&middle(include_str!("../lap/line.csv")));
        let land = Land::read(include_str!("../lap/land.txt"), line[0].0);
        let samples = measure(&line, step, &land);
        let near = Near::new(&samples.iter().map(|p| p.at).collect::<Vec<_>>(), PAST);
        let mut lap = Self {
            samples,
            step,
            land,
            near,
            wider: vec![],
            walls: vec![],
            behind: behind::Behind::none(),
            strip: Default::default(),
        };
        lap.wider = lap.room();
        lap.walls = lap.walls();
        lap.behind = behind::Behind::new(&lap);
        lap
    }

    /// Once round, metres.
    pub fn length(&self) -> f32 {
        self.samples.len() as f32 * self.step
    }

    fn sample(&self, s: f32) -> Sample {
        let n = self.samples.len();
        let u = s.rem_euclid(self.length()) / self.step;
        let i = (u as usize).min(n - 1);
        let t = u - i as f32;
        let (a, b) = (&self.samples[i], &self.samples[(i + 1) % n]);
        let (t2, t3) = (t * t, t * t * t);
        let (da, db) = (a.way * self.step, b.way * self.step);
        let (pa, pb) = (3.0 * t2 - 2.0 * t3, t3 - 2.0 * t2 + t);
        let heading = a.heading + turn(b.heading - a.heading) * t;
        Sample {
            at: a.at + (b.at - a.at) * pa + da * pb + db * (t3 - t2),
            y: a.y + (b.y - a.y) * pa + (a.grade * pb + b.grade * (t3 - t2)) * self.step,
            heading,
            way: way(heading),
            curvature: lerp(a.curvature, b.curvature, t),
            grade: lerp(a.grade, b.grade, t),
            half: lerp(a.half, b.half, t),
            bend: lerp(a.bend, b.bend, t),
        }
    }

    pub fn at(&self, s: f32) -> Frame {
        let p = self.sample(s);
        let bank = bank(p.curvature);
        let way = p.way;
        let flat = Vec3::new(way.x, 0.0, way.y);
        let fwd = (flat + Vec3::Y * p.grade).normalize();
        let right = (Vec3::new(-flat.z, 0.0, flat.x) - Vec3::Y * bank).normalize();
        Frame {
            pos: Vec3::new(p.at.x, p.y, p.at.y),
            fwd,
            right,
            up: right.cross(fwd).normalize(),
            curvature: p.curvature,
            grade: p.grade,
            bank,
            half_width: p.half,
        }
    }

    pub fn edges(&self, s: f32) -> Edges {
        edges(self.sample(s).bend)
    }

    /// Metres along, from 0 to the lap's length, and to the right of the middle.
    pub fn nearest(&self, x: f32, z: f32) -> (f32, f32) {
        let place = Vec2::new(x, z);
        let n = self.samples.len();
        let far = |i: usize| self.samples[i % n].at.distance_squared(place);
        let guess = self.near.guess(place, far);
        let best = (guess + n - 9..=guess + n + 9)
            .min_by(|&a, &b| far(a).total_cmp(&far(b)))
            .unwrap_or(guess);
        let first = (best % n) as f32 * self.step;
        let (mut s, mut lateral) = (first, 0.0);
        for _ in 0..4 {
            let p = self.sample(s);
            let way = p.way;
            let off = place - p.at;
            lateral = off.dot(Vec2::new(-way.y, way.x));
            // On the inside of a bend, a step along the middle covers less ground.
            let along = off.dot(way) / (1.0 - lateral * p.curvature).max(0.3);
            s = (s + along).clamp(first - 2.0, first + 2.0);
            if along.abs() < 1e-4 {
                break;
            }
        }
        (s.rem_euclid(self.length()), lateral)
    }

    /// The same place counted from the start line, and before it negative.
    fn signed(&self, s: f32) -> f32 {
        let length = self.length();
        if s > length * 0.5 { s - length } else { s }
    }

    /// How far from the middle it's level to this side.
    fn level(&self, s: f32, half: f32, side: f32) -> f32 {
        let s = self.signed(s);
        let yards = YARDS.iter().filter(|yard| yard.2.sign() == side);
        yards.fold(half + LEVEL, |level, &(from, to, _, wide)| {
            let open = smoothstep(from - OPENS, from, s) * (1.0 - smoothstep(to, to + OPENS, s));
            level + (wide - level).max(0.0) * open
        })
    }

    fn section(&self, x: f32, z: f32) -> (f32, f32, f32, Sample) {
        let (s, lateral) = self.nearest(x, z);
        let p = self.sample(s);
        let level = self.level(s, p.half, lateral.signum());
        let t = smoothstep(level, level + MEETS, lateral.abs());
        let made = p.y - bank(p.curvature) * lateral.clamp(-p.half - LEVEL, p.half + LEVEL);
        let made = made + RISES * on_kerb(&p, lateral);
        let height = match t {
            0.0 => made,
            1.0 => self.land.height(x, z),
            t => lerp(made, self.land.height(x, z), t),
        };
        (height + Bank::up(s, lateral), s, lateral, p)
    }

    pub fn height(&self, x: f32, z: f32) -> f32 {
        self.section(x, z).0
    }

    /// How high it is and how it leans, for drawing: without the kerbs' ridges, as [`Self::height`].
    pub fn lies(&self, x: f32, z: f32) -> (f32, Vec3) {
        let section = self.section(x, z);
        (section.0, self.leans(x, z, &section))
    }

    fn leans(&self, x: f32, z: f32, &(here, s, lateral, ref p): &(f32, f32, f32, Sample)) -> Vec3 {
        let out = lateral.abs() - p.half;
        if out < LEVEL - 0.3 && !(-0.2..KERB + FALLS + 0.2).contains(&out) {
            self.at(s).up
        } else {
            const E: f32 = 0.3;
            let dx = self.height(x + E, z) - here;
            let dz = self.height(x, z + E) - here;
            Vec3::new(-dx, E, -dz).normalize()
        }
    }

    pub fn ground(&self, x: f32, z: f32) -> Ground {
        let section = self.section(x, z);
        let normal = self.leans(x, z, &section);
        let (height, s, lateral, p) = section;
        let kerb = on_kerb(&p, lateral);
        let height = height + HUMS * kerb * (std::f32::consts::TAU * s).sin();
        Ground {
            height,
            normal,
            surface: if yard::is_paved(self.signed(s), lateral) {
                Surface::Asphalt
            } else {
                surface(&p, lateral)
            },
            way: crate::Way::Lap,
            s,
            lateral,
        }
    }
}

impl Default for Lap {
    fn default() -> Self {
        Self::new()
    }
}

fn edges(bend: f32) -> Edges {
    let kerb = KERB * smoothstep(0.0022, 0.0042, bend.abs());
    // A bend to the right has its outside on the left.
    let gravel = |out: f32| smoothstep(0.0045, 0.0085, bend * out);
    Edges {
        kerb: [kerb; 2],
        gravel: [gravel(1.0), gravel(-1.0)],
        bend,
    }
}

/// How high on a kerb that is: 0 beside it, 1 on its ridge.
fn on_kerb(p: &Sample, lateral: f32) -> f32 {
    let out = lateral.abs() - p.half;
    if !(0.0..KERB + FALLS).contains(&out) {
        return 0.0;
    }
    let up = (out / KERB).min((KERB + FALLS - out) / FALLS);
    up * edges(p.bend).kerb[usize::from(lateral > 0.0)] / KERB
}

fn surface(p: &Sample, lateral: f32) -> Surface {
    let side = usize::from(lateral > 0.0);
    let out = lateral.abs() - p.half;
    let edges = edges(p.bend);
    if out <= edges.kerb[side] * (1.0 + STONES) {
        Surface::Asphalt
    } else if edges.gravel[side] > 0.5 && (GRAVEL.0..GRAVEL.1).contains(&out) {
        Surface::Gravel
    } else {
        Surface::Grass
    }
}

/// Which way a heading goes: 0 is -Z, and it grows to the right.
fn way(heading: f32) -> Vec2 {
    Vec2::new(heading.sin(), -heading.cos())
}

/// The same turn, the short way round.
fn turn(by: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    (by + PI).rem_euclid(TAU) - PI
}

/// Drop per metre to the right. A race track leans less than a country road.
fn bank(curvature: f32) -> f32 {
    (curvature * 2.5).clamp(-0.045, 0.045)
}

/// What `of` is at `i` and round it, softly: a closed line has no ends.
fn soft<T>(count: usize, i: usize, reach: i32, of: impl Fn(usize) -> T) -> T
where
    T: std::ops::Mul<f32, Output = T> + std::iter::Sum,
{
    let weight = |d: i32| (1.0 - (d as f32 / (reach + 1) as f32).powi(2)).powi(2);
    let all: f32 = (-reach..=reach).map(weight).sum();
    (-reach..=reach)
        .map(|d| of((i as i32 + d).rem_euclid(count as i32) as usize) * (weight(d) / all))
        .sum()
}
