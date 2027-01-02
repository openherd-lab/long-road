//! One slab of road, land and water, built in small steps so that no frame takes long.

mod fineness;
mod known;
mod sheet;
pub mod side;

use self::{fineness::Fineness, known::Known, sheet::Sheet};
use super::{
    FOR_PAINT, NOT_MIRRORED,
    ground::{SLAB, Skins, TILE, WIDE, reaches, water},
    lie::{COARSE, Corners, Lie},
};
use bevy::{
    camera::visibility::{RenderLayers, VisibilityRange},
    light::NotShadowCaster,
    prelude::*,
};
use road::{Road, Surface};
use std::ops::Range;

/// Metres to the side where the strip has its points.
const ACROSS: [f32; 31] = [
    -16.5, -15.0, -12.0, -9.8, -8.6, -7.5, -6.7, -5.9, -5.0, -4.2, -3.75, -2.8, -1.85, -0.9, -0.3,
    0.0, 0.3, 0.9, 1.85, 2.8, 3.75, 4.2, 5.0, 5.9, 6.7, 7.5, 8.6, 9.8, 12.0, 15.0, 16.5,
];
/// Metres along between the strip's points.
const ALONG: f32 = 2.0;
/// Further off than this a strip has fewer points.
const NEAR: f32 = 500.0;
/// Nobody on the long road has land further off than this. On the race track it would be what lies
/// beyond that road, behind two woods.
const SEEN: f32 = 1800.0;
/// The grid dips under the strip up to here.
const UNDER: f32 = 14.0;

/// The grid is worked out in this many columns, and drawn in `COLUMNS / JOINED` meshes.
const COLUMNS: usize = 16;
const JOINED: usize = 4;

/// A slab on its way: first the strip, then column after column of the grid.
pub struct Work {
    pub index: i32,
    pub entities: Vec<Entity>,
    next: usize,
    grid: Sheet,
    known: Known,
}

/// What a slab is built from, and where it goes.
pub struct Site<'a, 'w, 's> {
    pub commands: &'a mut Commands<'w, 's>,
    pub road: &'a Road,
    pub skins: &'a Skins,
    pub lie: &'a mut Lie,
    pub meshes: &'a mut Assets<Mesh>,
}

impl Site<'_, '_, '_> {
    fn piece(&mut self, mut sheet: Sheet, x: f32, z: f32) -> (Mesh3d, Transform) {
        // Around its own middle, so positions stay exact far down the road.
        let at = Vec3::new(x, 0.0, z);
        let mile = self.road.placed(self.road.index_of(z - SLAB * 0.5));
        let drive = mile.beside_drive(sheet.positions.iter().map(|p| p.xz()));
        sheet.positions.iter_mut().for_each(|p| *p -= at);
        let mut mesh = sheet.mesh();
        // So no other ground pays for it: the shader reads it only where it is.
        if let Some(drive) = drive {
            mesh.insert_attribute(Mesh::ATTRIBUTE_UV_1, drive);
        }
        (
            Mesh3d(self.meshes.add(mesh)),
            Transform::from_translation(at),
        )
    }

    fn spawn(&mut self, sheet: Sheet, x: f32, z: f32) -> Entity {
        let piece = self.piece(sheet, x, z);
        let land = MeshMaterial3d(self.skins.land.clone());
        let seen = VisibilityRange {
            use_aabb: true,
            ..VisibilityRange::abrupt(0.0, SEEN)
        };
        self.commands
            .spawn((piece, land, seen, NotShadowCaster))
            .id()
    }

    /// Twice: for your eyes, and for what your car's paint mirrors. And each from near and from afar.
    fn spawn_road(&mut self, sheet: Sheet, at: (f32, f32)) -> [Entity; 4] {
        let far = sheet.coarser(ACROSS.len());
        let [a, b] = self.spawn_strip(sheet, at, 0.0..NEAR);
        let [c, d] = self.spawn_strip(far, at, NEAR..f32::INFINITY);
        [a, b, c, d]
    }

    fn spawn_strip(&mut self, sheet: Sheet, (x, z): (f32, f32), seen: Range<f32>) -> [Entity; 2] {
        let piece = self.piece(sheet, x, z);
        let seen = VisibilityRange {
            // Its own place is where the slab begins, which may be far to the side.
            use_aabb: true,
            ..VisibilityRange::abrupt(seen.start, seen.end)
        };
        let for_whom = [
            // A picture can't be drawn with itself in it.
            (self.skins.ground.clone(), NOT_MIRRORED),
            (self.skins.beside.clone(), FOR_PAINT),
        ];
        for_whom.map(|(skin, layer)| {
            self.commands
                .spawn((
                    piece.clone(),
                    seen.clone(),
                    MeshMaterial3d(skin),
                    NotShadowCaster,
                    RenderLayers::layer(layer),
                ))
                .id()
        })
    }

    fn spawn_water(&mut self, at: Vec3) -> Entity {
        let water = water(self.skins, self.meshes);
        self.commands
            .spawn((water, Transform::from_translation(at)))
            .id()
    }
}

/// How high above the lake, 0 to 1 at ten metres; 1 where there is none.
fn over_water(water: Option<f32>, y: f32) -> f32 {
    water.map_or(1.0, |w| ((y - w) * 0.1).clamp(0.0, 1.0))
}

impl Work {
    pub fn new(index: i32) -> Self {
        Self {
            index,
            next: 0,
            grid: default(),
            known: default(),
            entities: vec![],
        }
    }

    pub fn is_done(&self) -> bool {
        self.next == COLUMNS + 1
    }

    pub fn step(&mut self, site: &mut Site) {
        let step = self.next;
        self.next += 1;
        let road = site.road;
        let (z0, z1) = (-self.index as f32 * SLAB, -(self.index + 1) as f32 * SLAB);
        for z in [z0 + 30.0, z1, z1 - 130.0] {
            site.lie.plant(road, road.index_of(z));
        }
        let middle = (z0 + z1) * 0.5;
        let water = road.placed(road.index_of(middle)).water();
        if step == 0 {
            let strip = strip(road, site.lie, water, (z0, z1));
            self.entities.extend(site.spawn_road(strip, (0.0, z0)));
            for (strip, at) in side::strips(road, site.lie, (z0, z1)) {
                self.entities.extend(site.spawn_road(strip, (at.x, at.z)));
            }
            return;
        }
        self.grid_column(step, site, water, (z0, z1));
        if step.is_multiple_of(JOINED) {
            let grid = std::mem::take(&mut self.grid);
            let x = ((step / JOINED) as f32 - 2.5) * WIDE * 0.5;
            self.entities.push(site.spawn(grid, x, z0));
        }
        if step == COLUMNS
            && let Some(water) = water
        {
            self.entities
                .push(site.spawn_water(Vec3::new(0.0, water, middle)));
        }
    }

    /// One of `COLUMNS` columns of the grid, `step` from 1.
    fn grid_column(
        &mut self,
        step: usize,
        site: &mut Site,
        water: Option<f32>,
        (z0, z1): (f32, f32),
    ) {
        let column = (step - 1) as i32;
        let tiles = (WIDE / TILE) as i32;
        let wide = tiles * 2 / COLUMNS as i32;
        let end = if step == COLUMNS {
            tiles
        } else {
            -tiles + (column + 1) * wide
        };
        let mut fineness = Fineness {
            road: site.road,
            sides: default(),
        };
        for j in (z1 / TILE).round() as i32..(z0 / TILE).round() as i32 {
            for i in -tiles + column * wide..end {
                let tile = Tile {
                    road: site.road,
                    corner: Vec2::new(i as f32 * TILE, j as f32 * TILE),
                    n: fineness.of(i, j),
                    near: fineness.is_near(i, j),
                    beside: [
                        fineness.of(i - 1, j),
                        fineness.of(i + 1, j),
                        fineness.of(i, j - 1),
                        fineness.of(i, j + 1),
                    ],
                };
                tile.add_to(&mut self.grid, (site.lie, &mut self.known), water);
            }
        }
    }
}

/// A drive's gravel is the shader's work: it's finer than the strip's points.
fn on_drive(road: &Road, p: Vec3) -> bool {
    let beside = road
        .placed(road.index_of(p.z))
        .beside_drive([p.xz()].into_iter());
    beside.is_some_and(|all| all[0].x.abs() < 2.0)
}

/// The strip: the stretch of road whose middle lies in this slab.
fn strip(road: &Road, lie: &mut Lie, water: Option<f32>, (z0, z1): (f32, f32)) -> Sheet {
    let (from, to) = (reaches(road, z0), reaches(road, z1));
    let rows = ((to - from) / ALONG).ceil().max(1.0) as usize;
    let mut strip = Sheet::default();
    for row in 0..=rows {
        let s = from + (to - from) * row as f32 / rows as f32;
        let frame = road.at(s);
        let right = Vec3::new(frame.right.x, 0.0, frame.right.z).normalize();
        for lateral in ACROSS {
            let mut p = frame.pos + right * lateral;
            let ground = road.ground(p.x, p.z);
            p.y = ground.height;
            // A lay-by: gravel where the shader would expect grass.
            let side = lateral.abs();
            let stony = if side > 5.5 {
                ground.surface == Surface::Gravel && !on_drive(road, p)
            } else {
                let out = frame.pos + right * lateral * 1.3;
                side > 4.9 && road.ground(out.x, out.z).surface == Surface::Gravel
            };
            let sun = lie.sun(road, p.x, p.z);
            let ground = if stony {
                -1.0
            } else if side < 4.0 {
                // No trees on the asphalt: there it says how deep water stands in the wet.
                road.puddle(s, lateral).min(0.5) * 2.0
            } else {
                lie.wooded(p.x, p.z) * ((side - 5.0) / 6.0).clamp(0.0, 1.0)
            };
            strip.colours.push(Vec4::new(
                sun,
                lie.woods(p.x, p.y + 0.2, p.z, 2.0),
                ground,
                over_water(water, p.y),
            ));
            if side > 16.0 {
                p.y -= 0.7;
            }
            strip.positions.push(p);
            strip.uvs.push(Vec2::new(lateral, s));
        }
    }
    strip.join_rows(rows);
    strip
}

/// One square of the grid.
struct Tile<'a> {
    road: &'a Road,
    corner: Vec2,
    /// How fine it is, and those to the left, to the right, before and behind.
    n: i32,
    beside: [i32; 4],
    /// Whether a road's strip may lie over it.
    near: bool,
}

impl Tile<'_> {
    fn add_to(&self, sheet: &mut Sheet, (lie, known): (&mut Lie, &mut Known), water: Option<f32>) {
        let n = self.n;
        let step = TILE / n as f32;
        let first = sheet.positions.len();
        for b in 0..=n {
            for a in 0..=n {
                let (x, z) = (
                    self.corner.x + a as f32 * step,
                    self.corner.y + b as f32 * step,
                );
                let y = self.height_at(known, (a, b), x, z);
                sheet.positions.push(Vec3::new(x, y, z));
                sheet.normals.push(self.normal((lie, known), x, z));
                let on_road = if n == 4 && known.side(self.road, x, z) < 9.0 {
                    9.0
                } else {
                    99.0
                };
                sheet.uvs.push(Vec2::new(on_road, 0.0));
                let sun = lie.sun(self.road, x, z);
                sheet.colours.push(Vec4::new(
                    sun,
                    lie.woods(x, y + 0.2, z, 2.0),
                    lie.wooded(x, z),
                    over_water(water, y),
                ));
                if a < n && b < n {
                    let q = first as u32 + (b * (n + 1) + a) as u32;
                    let r = q + n as u32 + 1;
                    sheet.indices.extend([q, r, q + 1, q + 1, r, r + 1]);
                }
            }
        }
        if n < 4 {
            let tile = (self.corner / TILE).round().as_ivec2();
            let heights = sheet.positions[first..].iter().map(|p| p.y).collect();
            lie.draws((tile.x, tile.y), Corners { n, heights });
        }
    }

    /// The land, a little lower where the strip lies over it.
    fn height(&self, known: &mut Known, x: f32, z: f32) -> f32 {
        let y = known.height(self.road, x, z);
        if !self.near {
            return y;
        }
        let side = known.side(self.road, x, z);
        y - 1.2 * ((UNDER - side) / 4.0).clamp(0.0, 1.0)
    }

    /// The height of corner `a`, `b`. Along a coarser neighbour it lies on its straight edge.
    fn height_at(&self, known: &mut Known, (a, b): (i32, i32), x: f32, z: f32) -> f32 {
        let n = self.n;
        let sides = [
            (a == 0, false),
            (a == n, false),
            (b == 0, true),
            (b == n, true),
        ];
        let edge = sides
            .into_iter()
            .zip(self.beside)
            .find(|&((on_it, _), m)| on_it && m < n);
        let Some(((_, along_x), m)) = edge else {
            return self.height(known, x, z);
        };
        let wide = TILE / m as f32;
        let (start, at) = if along_x {
            (self.corner.x, x)
        } else {
            (self.corner.y, z)
        };
        let low = start + ((at - start) / wide).floor() * wide;
        let t = (at - low) / wide;
        let mut y = |v: f32| {
            if along_x {
                self.height(known, v, z)
            } else {
                self.height(known, x, v)
            }
        };
        if t == 0.0 {
            y(low)
        } else {
            y(low) * (1.0 - t) + y(low + wide) * t
        }
    }

    fn normal(&self, (lie, known): (&mut Lie, &mut Known), x: f32, z: f32) -> Vec3 {
        let fine = self.near;
        let mut height = |x: f32, z: f32| {
            if fine {
                known.height(self.road, x, z)
            } else {
                lie.height(self.road, x, z)
            }
        };
        let d = if fine {
            TILE / self.n as f32 * 0.5
        } else {
            COARSE * 0.6
        };
        Vec3::new(
            height(x - d, z) - height(x + d, z),
            2.0 * d,
            height(x, z - d) - height(x, z + d),
        )
        .normalize()
    }
}
