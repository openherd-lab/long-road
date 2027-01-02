//! The race car's nose is of carbon, which doesn't crumple: it breaks. In up to three pieces, left,
//! middle and right, cut from its own body when the game starts, so that they have its paint and its
//! numbers. What stays on the car ends in a jagged edge: see `snapped_at` in `look/bent.wesl`, which has
//! the same numbers.
//!
//! The others' front wings are bolted on, and tear off the same way: one sees the dark behind the wheel
//! then. See `wing_at` there.

use super::{
    Battered, Part, Skin, bent_tag,
    bumpers::{AllCars, Leaving, Loose},
};
use crate::{car_body::racer, look::CarMaterial, replay::Tape};
use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, VertexAttributeValues},
    prelude::*,
};
use wreck::Wreck;

/// A piece goes once the metal behind it has moved this far, metres.
const SNAPS: f32 = 0.30;
/// Half as wide as the middle piece.
const HALF: f32 = 0.33;

/// A wing's bolts give once the metal round them has moved this far, metres.
const TEARS: f32 = 0.34;
/// How fast a wing springs away to its side, m/s.
const CLEAR: f32 = 2.5;
/// Where a wing begins, metres from the middle, and its front and its rear edge.
const WING: f32 = 0.62;
const WING_Z: [f32; 2] = [-1.66, -0.70];
/// It ends below the windows.
const WING_TOP: f32 = 0.82;

/// How many pieces a car can lose: left, middle and right of a nose, the left wing and the right one.
pub const PIECES: usize = 5;
const NOSE: usize = 3;

/// Which of them are off.
pub fn snapped(wreck: &Wreck, racer: bool) -> [bool; PIECES] {
    let moved = |x, y, z| wreck.folded_at(Vec3::new(x, y, z)).length();
    std::array::from_fn(|which| match which {
        0..NOSE if racer => moved((which as f32 - 1.0) * 0.6, 0.42, Wreck::LOW.z) > SNAPS,
        NOSE.. if !racer => moved(side(which) * 0.76, 0.6, -1.25) > TEARS,
        _ => false,
    })
}

/// -1 for the left wing, 1 for the right one.
fn side(which: usize) -> f32 {
    if which == NOSE { -1.0 } else { 1.0 }
}

/// Metres from `at` to each side of piece `which`, more than 0 inside: the torn edge behind it, and the
/// breaks to its neighbours.
fn inside(at: Vec3, which: usize) -> [f32; 3] {
    let zigzag = |v: f32| (v.rem_euclid(1.0) - 0.5).abs() * 2.0;
    if which >= NOSE {
        let torn = 0.07 * zigzag(at.y * 4.3) + 0.03 * zigzag(at.y * 11.0);
        return [
            (at.x * side(which) - WING).min(WING_TOP - at.y),
            at.z - WING_Z[0] - torn,
            WING_Z[1] + torn - at.z,
        ];
    }
    let edge =
        -1.66 + 0.10 * zigzag(at.x * 3.1 + at.y * 1.7) + 0.05 * zigzag(at.x * 8.3 - at.y * 6.1);
    let (left, right) = (at.x + HALF, HALF - at.x);
    let (left, right) = match which {
        0 => (f32::MAX, -left),
        1 => (left, right),
        _ => (-right, f32::MAX),
    };
    [edge - at.z, left, right]
}

#[derive(Default)]
struct Piece {
    looks: Vec<(Handle<Mesh>, Handle<CarMaterial>)>,
    low: Vec3,
    high: Vec3,
}

impl Piece {
    fn new() -> Self {
        Self {
            looks: Vec::new(),
            low: Vec3::INFINITY,
            high: Vec3::NEG_INFINITY,
        }
    }
}

#[derive(Resource, Default)]
pub struct Pieces([Piece; PIECES]);

/// Cuts them out.
pub fn cut(
    mut pieces: ResMut<Pieces>,
    mut meshes: ResMut<Assets<Mesh>>,
    body: Query<(&Skin, &Mesh3d, &MeshMaterial3d<CarMaterial>)>,
) {
    for (which, piece) in pieces.0.iter_mut().enumerate() {
        *piece = Piece::new();
        if racer() != (which < NOSE) {
            continue;
        }
        for (_, mesh, material) in &body {
            let Some(part) = meshes
                .get(&mesh.0)
                .and_then(|mesh| only(mesh, which, piece))
            else {
                continue;
            };
            piece.looks.push((meshes.add(part), material.0.clone()));
        }
    }
}

/// A corner of a cut triangle: how much of each of the old three corners is in it.
type Corner = ([usize; 3], Vec3);

/// The part of a triangle that is inside, where `sides` has what `inside` says of its corners.
fn clipped(sides: [[f32; 3]; 3]) -> Vec<Vec3> {
    let mut all = vec![Vec3::X, Vec3::Y, Vec3::Z];
    for side in 0..3 {
        let to = Vec3::from(sides.map(|corner| corner[side].min(9.0)));
        let before = std::mem::take(&mut all);
        for (i, &here) in before.iter().enumerate() {
            let next = before[(i + 1) % before.len()];
            let (d, e) = (here.dot(to), next.dot(to));
            if d >= 0.0 {
                all.push(here);
            }
            if (d >= 0.0) != (e >= 0.0) {
                all.push(here.lerp(next, d / (d - e)));
            }
        }
    }
    all
}

/// The part of `mesh` that belongs to piece `which`. Triangles on its edge are cut through: it breaks
/// along the zigzag, not along them.
fn only(mesh: &Mesh, which: usize, piece: &mut Piece) -> Option<Mesh> {
    let Some(VertexAttributeValues::Float32x3(at)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        return None;
    };
    let sides: Vec<[f32; 3]> = at.iter().map(|&p| inside(p.into(), which)).collect();
    let indices: Vec<usize> = mesh.indices()?.iter().collect();
    let (mut kept, mut new) = (Vec::<Corner>::new(), vec![u32::MAX; at.len()]);
    let mut out = Vec::new();
    for &of in indices.as_chunks::<3>().0 {
        let corners = of.map(|i| sides[i]);
        // Most of a car is nowhere near.
        if (0..3).any(|side| corners.iter().all(|corner| corner[side] < 0.0)) {
            continue;
        }
        let shares = clipped(corners);
        let corners: Vec<u32> = shares
            .iter()
            .map(|&share| {
                let fresh = kept.len() as u32;
                // Whole corners are shared with the next triangle, as they were.
                let whole = (0..3).find(|&i| share[i] == 1.0).map(|i| of[i]);
                if let Some(old) = whole.filter(|&i| new[i] != u32::MAX) {
                    return new[old];
                }
                if let Some(old) = whole {
                    new[old] = fresh;
                }
                kept.push((of, share));
                fresh
            })
            .collect();
        for i in 2..corners.len() {
            out.extend([corners[0], corners[i - 1], corners[i]]);
        }
    }
    if out.is_empty() {
        return None;
    }
    for corner in &kept {
        let spot = Vec3::from(mixed(at, corner));
        (piece.low, piece.high) = (piece.low.min(spot), piece.high.max(spot));
    }
    let mut part = Mesh::new(mesh.primitive_topology(), RenderAssetUsages::RENDER_WORLD);
    for (attribute, values) in mesh.attributes() {
        part.insert_attribute(*attribute, some(values, &kept)?);
    }
    part.insert_indices(Indices::U32(out));
    Some(part)
}

/// What a corner has of one thing. Exactly what its three have, if that's the same: a colour's last
/// number says what something is made of.
fn mixed<const N: usize>(all: &[[f32; N]], (of, share): &Corner) -> [f32; N] {
    let [a, b, c] = of.map(|i| all[i]);
    if share.x == 1.0 {
        return a;
    }
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * share.y + (c[i] - a[i]) * share.z)
}

/// These corners' numbers only.
fn some(values: &VertexAttributeValues, kept: &[Corner]) -> Option<VertexAttributeValues> {
    use VertexAttributeValues::{Float32x2, Float32x3, Float32x4};
    Some(match values {
        Float32x2(all) => Float32x2(kept.iter().map(|corner| mixed(all, corner)).collect()),
        Float32x3(all) => Float32x3(kept.iter().map(|corner| mixed(all, corner)).collect()),
        Float32x4(all) => Float32x4(kept.iter().map(|corner| mixed(all, corner)).collect()),
        _ => return None,
    })
}

/// Lets go of what has just broken.
pub fn snap(
    mut leaving: Leaving,
    (all, pieces, tape): (AllCars, Res<Pieces>, Res<Tape>),
    mut cars: Query<(&mut Battered, &Transform)>,
) {
    for (mut hurt, pose) in cars.iter_mut().filter(|(hurt, _)| hurt.who.is_none()) {
        let (car, wreck) = all.car(None);
        let now = if wreck.version() == 0 {
            [false; PIECES]
        } else {
            snapped(wreck, racer())
        };
        // Once off, it stays off until the car is whole again, which starts a new `Battered`.
        for which in 0..PIECES {
            if !now[which] || hurt.snapped[which] {
                continue;
            }
            hurt.snapped[which] = true;
            let piece = &pieces.0[which];
            if tape.rewound || piece.looks.is_empty() {
                continue;
            }
            let (middle, half) = (
                (piece.low + piece.high) / 2.0,
                (piece.high - piece.low) / 2.0,
            );
            let at = *pose * Transform::from_translation(middle);
            let out = if which < NOSE {
                Vec3::new(which as f32 - 1.0, 0.7, -0.6)
            } else {
                Vec3::new(side(which), 0.5, 0.0)
            };
            let corners = [
                Vec3::new(-half.x, 0.0, -half.z),
                Vec3::new(half.x, 0.0, -half.z),
                Vec3::new(-half.x, 0.0, half.z),
                Vec3::new(half.x, 0.0, half.z),
                Vec3::Y * half.y,
            ];
            let mut loose = Loose::panel(car, at.translation, out, corners);
            if which >= NOSE {
                // Clear of its own car, which would roll over it.
                loose = loose.hurled(car.rot * Vec3::X * side(which) * CLEAR);
            }
            leaving.lay(wreck, |commands, slot| {
                let mut whole = commands.spawn((loose, at, Visibility::default()));
                whole.with_children(|whole| {
                    for (mesh, material) in &piece.looks {
                        whole.spawn((
                            Mesh3d(mesh.clone()),
                            MeshMaterial3d(material.clone()),
                            Transform::from_translation(-middle),
                            bent_tag(slot, Part::Body, false),
                        ));
                    }
                });
                whole.id()
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{drive::Drive, world::TheRoad};
    use car::STEP;
    use robot::crash::Kind;

    #[test]
    fn a_tree_breaks_the_nose_and_a_bush_doesnt() {
        let road = TheRoad::default();
        for (kind, breaks) in [
            (Kind::Tree, true),
            (Kind::Bush, false),
            (Kind::Cones, false),
        ] {
            let (mut drive, mut others) = Drive::before_crash(kind, 300.0, &road).expect("a place");
            for _ in 0..(5.0 / STEP) as usize {
                drive.decide(&others, &road);
                drive.step(&mut others, &road);
            }
            let off = snapped(&drive.wreck, true);
            assert_eq!(off.contains(&true), breaks, "{kind:?}");
        }
    }

    #[test]
    fn what_hits_one_side_tears_a_wing_off() {
        let road = TheRoad::default();
        for (kind, off) in [
            (Kind::Corner, 1),
            (Kind::Tree, 0),
            (Kind::Rail, 0),
            (Kind::Car, 1),
            (Kind::Bush, 0),
        ] {
            let (mut drive, mut others) = Drive::before_crash(kind, 300.0, &road).expect("a place");
            for _ in 0..(5.0 / STEP) as usize {
                drive.decide(&others, &road);
                drive.step(&mut others, &road);
            }
            let moved = [-0.76, 0.76].map(|x| {
                let wing = Vec3::new(x, 0.6, -1.25);
                drive.wreck.folded_at(wing).length()
            });
            println!("{kind:?}: {moved:?}");
            let gone = snapped(&drive.wreck, false);
            assert_eq!(gone.iter().filter(|&&off| off).count(), off, "{kind:?}");
        }
    }

    /// Square metres of it, seen from above.
    fn area(mesh: &Mesh) -> f32 {
        let Some(VertexAttributeValues::Float32x3(at)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("no corners")
        };
        let all: Vec<usize> = mesh.indices().expect("triangles").iter().collect();
        let of = |[a, b, c]: &[usize; 3]| {
            let [a, b, c] = [a, b, c].map(|i| Vec3::from(at[*i]));
            (b - a).cross(c - a).length() / 2.0
        };
        all.as_chunks().0.iter().map(of).sum()
    }

    #[test]
    fn the_pieces_fit_together_and_end_in_the_zigzag() {
        // However large the triangles are, nothing is missing between the pieces, and nothing is double.
        for fine in [30, 80] {
            let plate = Plane3d::new(Vec3::Y, Vec2::new(0.9, 2.1));
            let plate = Mesh::from(plate.mesh().subdivisions(fine));
            let mut piece = Piece::new();
            let cut = [0, 1, 2].map(|i| area(&only(&plate, i, &mut piece).expect("a piece")));
            println!("{cut:?} m2, {} to {}", piece.low, piece.high);
            // 1.8 m wide, and from the front at -2.1 to the middle of the zigzag at -1.585.
            assert!((cut.iter().sum::<f32>() - 1.8 * 0.515).abs() < 0.02);
            assert!((cut[1] - 2.0 * HALF * 0.515).abs() < 0.03);
            assert!((-1.66..-1.50).contains(&piece.high.z) && piece.low.z == -2.1);
        }
    }
}
