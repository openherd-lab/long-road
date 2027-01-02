//! How a tree gets simpler with distance without a step that one sees.
//!
//! From one mesh to the next, half the sprays go and the others get larger. That was done in one frame,
//! right where a tree is large. Now every spray knows its middle and what becomes of it, and the shader
//! makes it smaller or larger by distance: `sized` in plants.wesl. Where the next mesh takes over,
//! what it leaves out has already shrunk to nothing, so nothing changes on the screen.

use super::leaves::Sheet;
use bevy::prelude::*;
use std::collections::HashSet;

/// What becomes of a spray or a piece of wood in a step.
#[derive(Clone, Copy, PartialEq)]
enum Fate {
    Stays = 0,
    Grows = 1,
    Goes = 2,
}

/// The corners of the sheet for all three meshes, told what becomes of them; `used` is what the second
/// and the third are made of. One that gets simpler only once (`steps`) stays as it's in the second.
pub fn in_steps(mut sheet: Sheet, used: [Vec<u32>; 2], steps: usize) -> [Mesh; 3] {
    let kept = used.each_ref().map(|used| used.iter().copied().collect());
    let all = sheet.indices.clone();
    let mut left = all.as_slice();
    while !left.is_empty() {
        let (piece, others) = left.split_at(Sheet::hangs_together(left));
        left = others;
        tell(&mut sheet, piece, &kept, steps);
    }
    let [light, distant] = used;
    [all, light, distant].map(|indices| {
        let mut one = sheet.clone();
        one.indices = indices;
        one.mesh()
    })
}

fn tell(sheet: &mut Sheet, piece: &[u32], kept: &[HashSet<u32>; 2], steps: usize) {
    let wood = sheet.uvs[piece[0] as usize][0] < 0.0;
    let fate = |step: usize| match (kept[step].contains(&piece[0]), wood) {
        _ if step >= steps => Fate::Stays,
        (false, _) => Fate::Goes,
        (true, true) => Fate::Stays,
        (true, false) => Fate::Grows,
    };
    let fates = (fate(0) as u32 + 4 * fate(1) as u32) as f32;
    let mut corners: Vec<usize> = piece.iter().map(|&corner| corner as usize).collect();
    corners.sort_unstable();
    corners.dedup();
    let sum: Vec3 = corners
        .iter()
        .map(|&i| Vec3::from(sheet.positions[i]))
        .sum();
    let middle = sum / corners.len() as f32;
    let goes = fate(0) == Fate::Goes || fate(1) == Fate::Goes;
    for &i in &corners {
        sheet.more[i][1] = fates;
        if !wood {
            // A leaf is white, and the shader knows: here's the way to the middle of its spray.
            let [x, y, z] = (middle - Vec3::from(sheet.positions[i])).to_array();
            let open = sheet.colours[i][3];
            sheet.colours[i] = [x, y, z, open];
        } else if goes {
            // Wood gets thinner, and for that it has to know how thick it is.
            sheet.uvs[i][1] = thick(sheet, &corners, i);
        }
    }
}

/// How far a twig's corner `i` is from its middle: half as far as from the other side, where the
/// normal is turned away.
fn thick(sheet: &Sheet, corners: &[usize], i: usize) -> f32 {
    let (at, n) = (Vec3::from(sheet.positions[i]), Vec3::from(sheet.normals[i]));
    let across = corners
        .iter()
        .filter(|&&j| Vec3::from(sheet.normals[j]).dot(n) < -0.3)
        .map(|&j| Vec3::from(sheet.positions[j]).distance(at))
        .fold(f32::MAX, f32::min);
    if across < 1.0 { across * 0.5 } else { 0.0 }
}

#[cfg(test)]
mod tests {
    use super::super::leaves::plant_mesh;
    use super::*;
    use bevy::mesh::VertexAttributeValues::{Float32x2, Float32x4};

    /// What the shader does, at the end of both steps: `sized` in plants.wesl.
    #[test]
    fn what_the_next_one_leaves_out_has_gone_before() {
        let bin = include_bytes!("../../../assets/plants/fir.bin");
        let [all, light, distant] = plant_mesh(bin, true, 2).seen;
        let Some(Float32x2(more)) = all.attribute(Mesh::ATTRIBUTE_UV_1) else {
            panic!("no numbers");
        };
        let used = |mesh: &Mesh| -> HashSet<usize> { mesh.indices().unwrap().iter().collect() };
        let [all, light, distant] = [&all, &light, &distant].map(used);
        assert!(all.len() > light.len() && light.len() > distant.len());
        for &i in &all {
            let fates = more[i][1] as u32;
            assert_eq!(fates % 4 == Fate::Goes as u32, !light.contains(&i));
            if light.contains(&i) {
                assert_eq!(fates / 4 == Fate::Goes as u32, !distant.contains(&i));
            }
        }
    }

    #[test]
    fn a_leaf_knows_the_middle_of_its_spray() {
        let bin = include_bytes!("../../../assets/plants/fir.bin");
        let [mesh, ..] = plant_mesh(bin, true, 2).seen;
        let places = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
        let places = places.as_float3().unwrap();
        let Some(Float32x4(ways)) = mesh.attribute(Mesh::ATTRIBUTE_COLOR) else {
            panic!("no colours");
        };
        let first: Vec<usize> = mesh.indices().unwrap().iter().take(3).collect();
        let middles = first
            .iter()
            .map(|&i| Vec3::from(places[i]) + Vec4::from(ways[i]).truncate());
        let middles: Vec<Vec3> = middles.collect();
        assert!(middles[0].distance(middles[1]) < 1e-4 && middles[0].distance(middles[2]) < 1e-4);
    }
}
