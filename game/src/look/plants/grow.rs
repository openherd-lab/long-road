//! What stands in each new slab, and its far pictures.

use super::lap::LAPS;
use super::{
    BUSH, FIR, Garden, Nursery, OAK, OLD_PINE, PINE, Plant, ROCK, YOUNG,
    leaves::{CARD, Sheet},
    mow::GRASS,
};
use crate::{
    drive::Drive,
    look::{
        ground::{SLAB, Slabs},
        lie::Lie,
        slab::side::off_road,
    },
    world::TheRoad,
};
use bevy::{
    camera::{primitives::Aabb, visibility::VisibilityRange},
    light::NotShadowCaster,
    prelude::*,
};
use road::noise::unit;
use road::{Kind, Prop, Road};
use std::f32::consts::TAU;

/// Metres from the middle of the road where a car seldom gets: here plants that nothing stops at may stand.
const EDGE: f32 = 13.0;

/// So many slabs in a row have their far pictures together: each species in each is one more thing to draw.
const ROW: i32 = 2;

pub fn grow(
    mut commands: Commands,
    slabs: Res<Slabs>,
    nursery: Res<Nursery>,
    (drive, road): (Res<Drive>, Res<TheRoad>),
    mut lie: ResMut<Lie>,
    mut garden: ResMut<Garden>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let garden = &mut *garden;
    garden
        .slabs
        .retain(|i, _| *i > LAPS / 2 || slabs.built.contains_key(i));
    let missing = slabs
        .built
        .keys()
        .filter(|i| !garden.slabs.contains_key(*i));
    let mut missing: Vec<i32> = missing.copied().collect();
    if drive.is_gone(&road) {
        // At the race track most of them are far off, behind its own woods: one a frame, the nearest first.
        let here = (-drive.car.pos.z / SLAB) as i32;
        missing.sort_by_key(|i| (i - here).abs());
        missing.truncate(1);
    }
    for index in missing {
        let mut plot = Plot::new(index, &nursery);
        plot.plant(&road.0, &mut lie);
        garden.slabs.insert(index, (plot.plants, plot.sheets));
    }
    let Garden { slabs, far, .. } = garden;
    // A row is there while all its slabs are: it comes and goes far off.
    let whole = |row: i32| (row * ROW..(row + 1) * ROW).all(|i| slabs.contains_key(&i));
    far.retain(|&row, entities| {
        let stays = whole(row);
        if !stays {
            entities.iter().for_each(|&e| commands.entity(e).despawn());
        }
        stays
    });
    let own = slabs.keys().filter(|i| **i < LAPS / 2);
    for row in own.map(|i| i.div_euclid(ROW)) {
        if whole(row) && !far.contains_key(&row) {
            let sheets = (row * ROW..(row + 1) * ROW).map(|i| &slabs[&i].1);
            far.insert(
                row,
                pictures(middle(row), sheets, &nursery, &mut meshes, &mut commands),
            );
        }
    }
}

/// The middle of a row, from which its pictures are measured.
fn middle(row: i32) -> Vec3 {
    Vec3::new(0.0, 0.0, -(row as f32 + 0.5) * ROW as f32 * SLAB)
}

/// The far pictures of a row, measured from its `middle`: of each species one mesh, from the
/// `sheets` of its slabs.
pub fn pictures<'a>(
    middle: Vec3,
    sheets: impl Iterator<Item = &'a Vec<Sheet>>,
    nursery: &Nursery,
    meshes: &mut Assets<Mesh>,
    commands: &mut Commands,
) -> Vec<Entity> {
    let mut all: Vec<Sheet> = nursery.species.iter().map(|_| default()).collect();
    for slab in sheets {
        all.iter_mut().zip(slab).for_each(|(all, one)| all.add(one));
    }
    all.into_iter()
        .zip(&nursery.species)
        .enumerate()
        .filter(|(_, (sheet, _))| !sheet.positions.is_empty())
        .map(|(species, (sheet, kind))| {
            let around = around(&sheet);
            commands
                .spawn((
                    Mesh3d(meshes.add(sheet.mesh())),
                    MeshMaterial3d(kind.far.clone()),
                    Transform::from_translation(middle),
                    around,
                    VisibilityRange::abrupt(0.0, seen_from(species)),
                    NotShadowCaster,
                ))
                .id()
        })
        .collect()
}

/// How far off a row's plants of a kind are there, from its middle. A bush is only a few pixels high from here on,
/// and every kind in every row is one more thing to draw.
fn seen_from(species: usize) -> f32 {
    match species {
        YOUNG => 750.0,
        BUSH.. => 500.0,
        _ => f32::MAX,
    }
}

/// The quads grow in the shader, so their box here is bigger than their points.
fn around(sheet: &Sheet) -> Aabb {
    let (mut low, mut high) = (Vec3::MAX, Vec3::MIN);
    for &p in &sheet.positions {
        low = low.min(Vec3::from(p));
        high = high.max(Vec3::from(p));
    }
    let more = Vec3::new(14.0, 1.0, 14.0);
    Aabb::from_min_max(low - more, high + more + Vec3::Y * 30.0)
}

/// Which pine or fir, by its `variety`, 0 to 1, and how much light it gets.
fn conifer(variety: f32, light: f32) -> usize {
    // One pine, then firs. Those with boughs down to the ground need light there.
    let which = (variety * 4.0).floor().min(3.0) as usize;
    let firs = if light > 0.5 {
        [0, 1, 2, 2]
    } else {
        [0, 1, 1, 2]
    };
    // In the open three pines in ten are old, broad ones. In a wood they grow slender.
    if light > 0.5 && variety < 0.075 {
        OLD_PINE
    } else {
        PINE + firs[which]
    }
}

/// Whether light reaches a tree's foot, 0 to 1: beside the road, and where few others stand.
fn in_the_light(side: f32, wooded: f32) -> f32 {
    let beside = 1.0 - ((side - 16.0) / 14.0).clamp(0.0, 1.0);
    let alone = 1.0 - ((wooded - 0.45) / 0.3).clamp(0.0, 1.0);
    beside.max(alone)
}

/// The plants of one slab on their way.
pub struct Plot<'a> {
    nursery: &'a Nursery,
    /// From this `z` to that one, which is less.
    reach: (f32, f32),
    middle: Vec3,
    plants: Vec<Plant>,
    /// The far pictures, by species.
    sheets: Vec<Sheet>,
}

impl<'a> Plot<'a> {
    fn new(index: i32, nursery: &'a Nursery) -> Self {
        let (z0, z1) = (-index as f32 * SLAB, -(index + 1) as f32 * SLAB);
        Self {
            reach: (z0, z1),
            ..Self::at(middle(index.div_euclid(ROW)), nursery)
        }
    }

    /// One without a reach of its own.
    pub fn at(middle: Vec3, nursery: &'a Nursery) -> Self {
        Self {
            nursery,
            reach: (0.0, 0.0),
            middle,
            plants: vec![],
            sheets: nursery.species.iter().map(|_| default()).collect(),
        }
    }

    /// To go on with one that was `grown`.
    pub fn again(
        (middle, plants, sheets): (Vec3, Vec<Plant>, Vec<Sheet>),
        nursery: &'a Nursery,
    ) -> Self {
        let mut plot = Self::at(middle, nursery);
        plot.plants = plants;
        if !sheets.is_empty() {
            plot.sheets = sheets;
        }
        plot
    }

    /// Its middle, its plants, and their far pictures by species.
    pub fn grown(self) -> (Vec3, Vec<Plant>, Vec<Sheet>) {
        (self.middle, self.plants, self.sheets)
    }

    fn plant(&mut self, road: &Road, lie: &mut Lie) {
        let (z0, z1) = self.reach;
        for mile in road.index_of(z0 - 0.01)..=road.index_of(z1 + 0.01) {
            let placed = road.placed(mile);
            for (i, prop) in placed.props().iter().enumerate() {
                let p = prop.pos + placed.origin;
                if p.z > z0 || p.z <= z1 {
                    continue;
                }
                let sun = lie.sun(road, p.x, p.z);
                let more = (prop.variety > 0.5) as usize;
                match prop.kind {
                    Kind::Pine => {
                        let side = off_road(road, p.x, p.z);
                        let light = in_the_light(side, lie.wooded(p.x, p.z));
                        let species = conifer(prop.variety, light);
                        self.tree(species, i, prop, p, (sun, lie), light);
                        if side > EDGE {
                            self.under(i, prop, p, (sun, lie));
                        }
                    }
                    Kind::Broadleaf => {
                        let leafy = (prop.variety > 0.6) as usize;
                        self.tree(OAK + leafy, i, prop, p, (sun, lie), 0.0);
                    }
                    // In the woods, every other bush is a young fir.
                    Kind::Bush if prop.variety < 0.5 && lie.wooded(p.x, p.z) > 0.1 => {
                        let size = 0.35 + 1.2 * prop.variety;
                        let young = Prop {
                            scale: prop.scale * size,
                            ..*prop
                        };
                        self.tree(YOUNG, i, &young, p, (sun, lie), 0.0);
                    }
                    Kind::Bush => {
                        let side = off_road(road, p.x, p.z);
                        let bare = ((side - GRASS + 8.0) / 8.0).clamp(0.0, 1.0);
                        self.tree(BUSH + more, i, prop, p, (sun, lie), bare);
                    }
                    Kind::Rock => self.rock(i, prop, p),
                    _ => {}
                }
            }
        }
    }

    /// What grows at the foot of a tree: young firs, and bushes where there's light. Nobody drives here.
    fn under(&mut self, i: usize, tree: &Prop, foot: Vec3, (sun, lie): (f32, &Lie)) {
        for n in 0..2_u32 {
            let by = |salt| unit(i as u32, salt + n * 10);
            if by(301) > 0.6 {
                continue;
            }
            let away = Vec2::from_angle(by(302) * TAU) * (1.6 + 2.6 * by(303));
            let p = foot + Vec3::new(away.x, 0.0, away.y);
            let bush = by(304) < 0.45;
            let small = Prop {
                scale: if bush {
                    0.7 + 0.6 * by(305)
                } else {
                    0.25 + 0.6 * by(305).powi(2)
                },
                yaw: by(306) * TAU,
                ..*tree
            };
            let species = if bush { BUSH } else { YOUNG };
            self.tree(
                species,
                i + 7919 * (n as usize + 1),
                &small,
                p,
                (sun, lie),
                1.0,
            );
        }
    }

    fn rock(&mut self, i: usize, prop: &Prop, p: Vec3) {
        self.plants.push(Plant {
            species: ROCK + (unit(i as u32, 77) * 3.0) as usize,
            at: Transform::from_translation(p - Vec3::Y * 0.12 * prop.scale)
                .with_rotation(Quat::from_rotation_y(prop.yaw))
                .with_scale(Vec3::splat(prop.scale * 1.25)),
            reach: 160.0,
            tag: 255,
        });
    }

    /// A tree or a bush at `p`, where the hills let this much `sun` through. Where nothing hides its
    /// stem, `bare` is 1: a bush where no grass grows, or a fir in the light.
    fn tree(
        &mut self,
        species: usize,
        i: usize,
        prop: &Prop,
        p: Vec3,
        (sun, lie): (f32, &Lie),
        bare: f32,
    ) {
        let kind = &self.nursery.species[species];
        let scale = prop.scale * kind.size;
        let half = kind.half * scale;
        // In hundredths, as the model has it.
        let tint = ((0.8 + 0.4 * unit(i as u32, 77)) * 100.0).floor();
        // Bushes have thin stems: they'd seem to float. The tall one only where no grass hides it.
        let stem = match species.checked_sub(BUSH) {
            Some(0) => 0.15 * half * bare,
            Some(_) => 0.3 * half,
            // This fir has no boughs below two metres, as in the shade they die. In the light it
            // stands that much deeper, and they reach the grass.
            None if species == FIR => 1.9 * prop.scale * bare,
            None => 0.0,
        };
        // What reaches its foot and its top past the other trees.
        let foot = lie.woods(p.x, p.y + half * 0.3, p.z, half + 2.0);
        let top = lie.woods(p.x, p.y + half * 1.7, p.z, half + 2.0);
        // Where the ground is drawn, which may be coarser than the land.
        let ground = lie.drawn(p.x, p.z).map_or(p.y, |(height, _)| height);
        let p = p.with_y(ground - 0.05 - stem);
        // Old pines had long to grow apart: no two are the same height.
        let old = if species == OLD_PINE {
            0.78 + 0.4 * unit(i as u32, 78)
        } else {
            1.0
        };
        self.stand(
            species,
            p,
            (prop.scale * old, prop.yaw),
            (tint, [sun, foot, top]),
        );
    }

    /// Puts it there just so: its size and which way it's turned, its tint in hundredths, and how much
    /// sun gets past the hills, and past other trees to its foot and its top.
    pub fn stand(
        &mut self,
        species: usize,
        p: Vec3,
        (scale, yaw): (f32, f32),
        (tint, [sun, foot, top]): (f32, [f32; 3]),
    ) {
        let kind = &self.nursery.species[species];
        let scale = scale * kind.size;
        self.plants.push(Plant {
            species,
            at: Transform::from_translation(p)
                .with_rotation(Quat::from_rotation_y(yaw))
                .with_scale(Vec3::splat(scale)),
            reach: kind.reach,
            tag: u32::from_le_bytes(
                [sun * 255.0, tint, foot * 255.0, top * 255.0].map(|n| n as u8),
            ),
        });
        let sheet = &mut self.sheets[species];
        for uv in CARD {
            sheet.positions.push((p - self.middle).to_array());
            sheet.normals.push([scale, yaw / TAU, 0.0]);
            sheet.uvs.push(uv);
            sheet.more.push([foot, top]);
            sheet.colours.push([tint / 100.0, 0.0, 0.0, sun]);
        }
        sheet.close_card();
    }
}
