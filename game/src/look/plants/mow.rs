//! Grass along the road, laid out a stretch at a time as the car comes near.

use super::{
    Garden, Nursery,
    leaves::{CARD, Sheet},
};
use crate::{
    camera::MainCamera,
    look::{
        NOT_MIRRORED,
        along::{Across, Came, Eye, mown},
        leaves_out,
        lie::Lie,
    },
    quality::Quality,
    world::TheRoad,
};
use bevy::{camera::visibility::RenderLayers, light::NotShadowCaster, mesh::MeshTag, prelude::*};
use road::noise::unit;
use road::{Road, Surface};
use std::f32::consts::PI;

/// Metres of road in a stretch.
const STRETCH: f32 = 16.0;
const GRASS_AHEAD: i32 = 7;
/// Metres to the side where grass can begin, and how far it goes from there.
const GRAVEL: f32 = 4.7;
const REACH: f32 = 24.0;
/// Metres from the middle of the road to where the grass ends.
pub const GRASS: f32 = GRAVEL + REACH;
/// From there single tall tufts go on into the woods, as far as this from where the grass begins.
const WOODS: f32 = 46.0;
/// For each tuft in the meadow so many out there.
const STRAY: f32 = 0.22;
/// From here on they stay out of the thick of a wood: on its brown floor one sees that they're flat.
const FLOOR: f32 = 15.0;
/// The net under a stretch.
const ROWS: usize = 8;
const COLUMNS: usize = 13;
/// Times `Has::grass`.
const TUFTS: f32 = 1500.0;

pub fn mow(
    mut commands: Commands,
    camera: Single<&Transform, With<MainCamera>>,
    (nursery, quality): (Res<Nursery>, Res<Quality>),
    road: Res<TheRoad>,
    mut lie: ResMut<Lie>,
    (mut garden, mut came): (ResMut<Garden>, Local<Came>),
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let eye = camera.translation;
    let here = Eye::new(&road.0, eye);
    let near: Vec<i32> = here
        .stretches(&road.0, STRETCH, (3, GRASS_AHEAD + 1))
        .collect();
    garden.mown.retain(|i, entities| {
        let stays = near.contains(i);
        if !stays {
            entities.iter().for_each(|&e| commands.entity(e).despawn());
        }
        stays
    });
    let tufts = (TUFTS * quality.has().grass) as u32;
    let first = came.at_once(eye, &here) && garden.mown.is_empty();
    for stretch in here.stretches(&road.0, STRETCH, (2, GRASS_AHEAD)) {
        if garden.mown.contains_key(&stretch) {
            continue;
        }
        let entities = [-1.0f32, 1.0]
            .into_iter()
            .map(|side| {
                let verge = Verge::new(&road.0, &mut lie, (stretch, side), eye.z);
                let mown = mown(&road.0, stretch, STRETCH);
                let tufts = if mown { 0 } else { tufts };
                commands
                    .spawn((
                        Mesh3d(meshes.add(verge.grass(tufts).mesh())),
                        MeshMaterial3d(nursery.grass.clone()),
                        MeshTag::new(255 | (100 << 8)),
                        Transform::from_translation(verge.middle),
                        NotShadowCaster,
                        RenderLayers::layer(NOT_MIRRORED),
                    ))
                    .id()
            })
            .collect();
        garden.mown.insert(stretch, entities);
        // All at once before the first picture and after a jump; after that one a frame.
        if !first {
            break;
        }
    }
}

/// For measuring what grass costs: `?try=nograss`.
pub fn wanted(mut bare: Local<Option<bool>>) -> bool {
    !*bare.get_or_insert_with(|| leaves_out("nograss"))
}

/// How dry the meadow is there, 0 to 1, in patches some metres across, and how thickly it grows, -1 to
/// 1, in clumps of a step or two.
pub fn meadow(x: f32, z: f32) -> (f32, f32) {
    let wide =
        (x * 0.31 + (z * 0.17).sin() * 1.9).sin() * (z * 0.23 + (x * 0.13).sin() * 2.3).sin();
    let small =
        (x * 1.13 + (z * 0.71).sin() * 1.4).sin() * (z * 0.97 + (x * 0.83).cos() * 1.7).sin();
    let clump = (x * 2.3 + (z * 1.9).sin() * 1.2).sin() * (z * 2.6 + (x * 1.4).sin() * 1.1).sin();
    let dry = (0.66 + 0.50 * wide + 0.28 * small).clamp(0.0, 1.0);
    (dry, clump)
}

/// One side of a stretch of road.
struct Verge {
    stretch: i32,
    side: f32,
    middle: Vec3,
    sun: f32,
    /// The ground on a coarse net, whether grass grows there, how much sun gets past the woods, and how
    /// thick they stand.
    net: Vec<[(Vec3, bool, Vec2); COLUMNS]>,
}

impl Verge {
    fn new(road: &Road, lie: &mut Lie, (stretch, side): (i32, f32), near: f32) -> Self {
        let at = |along| Across::new(road, stretch, (along, STRETCH), near);
        let middle = at(0.5).middle;
        let net = (0..=ROWS)
            .map(|row| {
                let across = at(row as f32 / ROWS as f32);
                std::array::from_fn(|column| {
                    let out = (column as f32 / (COLUMNS - 1) as f32).powf(1.5) * WOODS;
                    let p = across.out(side * (GRAVEL + out));
                    let g = road.ground(p.x, p.z);
                    let grows = g.surface == Surface::Grass
                        || (column == 0 && g.lateral.abs() < GRAVEL + 0.2);
                    let woods = lie.woods(p.x, g.height + 0.2, p.z, 2.0);
                    // Further out the land is drawn more coarsely than it is.
                    let drawn = lie.drawn(p.x, p.z).filter(|_| out > REACH * 0.8);
                    let height = drawn.map_or(g.height, |(height, _)| height);
                    let trees = Vec2::new(woods, lie.wooded(p.x, p.z));
                    (p.with_y(height), grows && g.normal.y > 0.75, trees)
                })
            })
            .collect();
        Self {
            stretch,
            side,
            middle,
            sun: lie.sun(road, middle.x + side * 9.0, middle.z),
            net,
        }
    }

    /// 0 to 1 for tuft `i`: `k` up to 7 tells its numbers apart.
    fn dice(&self, i: u32, k: u32) -> f32 {
        let place = (self.stretch * 2 + (self.side > 0.0) as i32) as u32 ^ 0x5bd1;
        unit(place, i * 8 + k)
    }

    fn grass(&self, tufts: u32) -> Sheet {
        let mut sheet = Sheet::default();
        for i in 0..tufts + (tufts as f32 * STRAY) as u32 {
            // Thickest just past the gravel, and thinning out under the trees.
            let out = if i < tufts {
                self.dice(i, 0).powf(1.9) * REACH
            } else {
                REACH * 0.75 + (WOODS - REACH * 0.75) * self.dice(i, 0).powf(1.5)
            };
            let lateral = GRAVEL + out;
            let Some((p, trees)) = self.ground(out / WOODS, self.dice(i, 1)) else {
                continue;
            };
            let woods = trees.x;
            if lateral > FLOOR && unit(i, self.stretch as u32 ^ 0x77) < trees.y * 1.15 {
                continue;
            }
            // Patches where it's thin, and a ragged start.
            let patch =
                0.5 + 0.5 * (p.x * 0.19 + (p.z * 0.13).sin() * 2.0).sin() * (p.z * 0.17).cos();
            let ragged = self.dice(i, 2);
            let sparse = 4.75 + 1.7 * ragged * ragged + 0.7 * patch;
            if self.dice(i, 3) >= 0.35 * patch && lateral >= sparse {
                self.tuft(&mut sheet, i, (p, woods), lateral, patch);
            }
        }
        sheet
    }

    /// The point between the knots of the net, `out` across and `along`, both 0 to 1, with the sun it
    /// gets past the woods and how thick they are. `None` where nothing grows.
    fn ground(&self, out: f32, along: f32) -> Option<(Vec3, Vec2)> {
        let across = out.powf(1.0 / 1.5) * (COLUMNS - 1) as f32;
        let along = along * ROWS as f32;
        let (row, column) = (
            (along as usize).min(ROWS - 1),
            (across as usize).min(COLUMNS - 2),
        );
        let (u, v) = (across - column as f32, along - row as f32);
        let knots = [(0, 0), (0, 1), (1, 0), (1, 1)].map(|(r, c)| self.net[row + r][column + c]);
        let grows = knots.iter().all(|knot| knot.1);
        grows.then(|| {
            let [a, b, c, d] = knots.map(|knot| knot.0);
            let at = a.lerp(b, u).lerp(c.lerp(d, u), v);
            let [a, b, c, d] = knots.map(|knot| knot.2);
            (at, a.lerp(b, u).lerp(c.lerp(d, u), v))
        })
    }

    fn tuft(&self, sheet: &mut Sheet, i: u32, (p, woods): (Vec3, f32), lateral: f32, patch: f32) {
        let r = |k| self.dice(i, k);
        let p = p - Vec3::Y * 0.04;
        // Low at the gravel, taller away from it.
        let rise = ((lateral - 4.6) / 4.5).clamp(0.0, 1.0);
        let (dry, clump) = meadow(p.x, p.z);
        let size = (0.45 + 0.75 * r(5)) * (0.42 + 0.68 * rise) * (1.1 - 0.35 * patch);
        let size = size * (1.0 + 0.30 * clump) * (1.0 + 0.15 * dry);
        // In the shade it's greener, and grows taller to the light.
        let deep = ((lateral - GRASS + 6.0) / 8.0).clamp(0.0, 1.0);
        let (size, dry) = (size * (1.0 + 0.45 * deep), dry * (1.0 - 0.8 * deep));
        // Which way it stands and how large it is, in one number, for the shader to find its foot by.
        let stands = (r(4) * 255.0).floor();
        let foot = stands + (size * 0.25).min(0.99);
        let (sin, cos) = (stands / 255.0 * PI).sin_cos();
        let wide = Vec3::new(cos, 0.0, sin) * 0.60 * size;
        let lean = Vec3::new(r(5) - 0.5, 0.0, r(6) - 0.5) * 0.22 * size;
        let up = Vec3::Y * 0.72 * size + lean;
        // Which of the four tufts in the photograph.
        let cell = (r(7) * 4.0).floor().min(3.0);
        let own = unit(i, self.stretch as u32 ^ 99);
        let green = (own * 0.35 + 0.5 * (1.0 - rise) + 0.75 * (1.0 - dry)).min(1.0);
        // Last year's blades are pale, fresh ones in a thick clump are deep.
        let tint = (0.66 + 0.24 * r(6)) * (1.0 + 0.22 * dry - 0.10 * clump);
        for [u, v] in CARD {
            let q = p + wide * (u * 2.0 - 1.0) + up * (1.0 - v) - self.middle;
            sheet.positions.push(q.to_array());
            sheet.normals.push([unit(i, 41), foot, woods]);
            sheet
                .uvs
                .push([(cell + 0.01 + u * 0.98) * 0.25, 0.01 + v * 0.58]);
            sheet.more.push([(1.0 - v) * 0.5, self.sun]);
            sheet.colours.push([
                tint * (1.10 - green * 0.52),
                tint,
                tint * (1.08 - green * 0.35),
                1.0 - 0.62 * v,
            ]);
        }
        sheet.close_card();
    }
}
