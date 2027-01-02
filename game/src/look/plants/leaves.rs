//! The meshes of plants and rocks.

use bevy::{
    asset::RenderAssetUsages,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};
use road::noise::unit;
use std::collections::BTreeSet;

/// A mesh of leaves on its way. What `normals` and `more` hold is up to the shader it's for.
#[derive(Default, Clone)]
pub struct Sheet {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub more: Vec<[f32; 2]>,
    pub colours: Vec<[f32; 4]>,
    pub indices: Vec<u32>,
}

/// The corners of a card, as places in its photograph.
pub const CARD: [[f32; 2]; 4] = [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]];

impl Sheet {
    /// Makes a card of the last four corners.
    pub fn close_card(&mut self) {
        let first = self.positions.len() as u32 - 4;
        self.indices
            .extend([0, 1, 2, 0, 2, 3].map(|corner| first + corner));
    }

    /// Puts another to this one.
    pub fn add(&mut self, other: &Self) {
        let first = self.positions.len() as u32;
        self.positions.extend(&other.positions);
        self.normals.extend(&other.normals);
        self.uvs.extend(&other.uvs);
        self.more.extend(&other.more);
        self.colours.extend(&other.colours);
        self.indices.extend(other.indices.iter().map(|i| first + i));
    }

    /// Every other spray of leaves, larger, and the wood if `wooden`. A spray is what hangs together.
    fn thinned(&self, wooden: bool) -> Self {
        // Half as many, nearly as much shade: entirely as much would stick out of the crown.
        const LARGER: f32 = 1.3;
        let mut out = self.clone();
        out.indices.clear();
        let mut odd = false;
        let mut left = self.indices.as_slice();
        while !left.is_empty() {
            let many = Self::hangs_together(left);
            let (spray, others) = left.split_at(many);
            left = others;
            let wood = self.uvs[spray[0] as usize][0] < 0.0;
            odd = !odd;
            if if wood { !wooden } else { odd } {
                continue;
            }
            out.indices.extend(spray);
            if !wood {
                out.enlarge(spray, LARGER);
            }
        }
        out
    }

    /// Without its twigs: what's wood stays only where it goes up by more than `least` metres.
    fn with_tall_wood(mut self, least: f32) -> Self {
        let mut kept = vec![];
        let mut left = self.indices.as_slice();
        while !left.is_empty() {
            let (piece, others) = left.split_at(Self::hangs_together(left));
            left = others;
            let heights = || piece.iter().map(|&i| self.positions[i as usize][1]);
            let (low, high) = heights().fold((f32::MAX, f32::MIN), |(low, high), y| {
                (low.min(y), high.max(y))
            });
            if self.uvs[piece[0] as usize][0] >= 0.0 || high - low > least {
                kept.extend(piece);
            }
        }
        self.indices = kept;
        self
    }

    /// How many of `indices`, from the first on, are triangles that share corners with those before.
    fn hangs_together(indices: &[u32]) -> usize {
        let mut last = indices[..3].iter().copied().max().unwrap_or(0);
        let more = indices
            .as_chunks::<3>()
            .0
            .iter()
            .skip(1)
            .take_while(|corners| {
                let joined = corners.iter().any(|&corner| corner <= last);
                last = corners.iter().copied().fold(last, u32::max);
                joined
            });
        3 + 3 * more.count()
    }

    fn enlarge(&mut self, spray: &[u32], by: f32) {
        let corners: BTreeSet<usize> = spray.iter().map(|&corner| corner as usize).collect();
        let sum: Vec3 = corners.iter().map(|&i| Vec3::from(self.positions[i])).sum();
        let middle = sum / corners.len() as f32;
        for i in corners {
            self.positions[i] = middle.lerp(Vec3::from(self.positions[i]), by).to_array();
        }
    }

    pub fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, self.more)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colours)
        .with_inserted_indices(Indices::U32(self.indices))
    }
}

struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn floats<const N: usize>(&mut self) -> [f32; N] {
        std::array::from_fn(|_| f32::from_le_bytes(self.take()))
    }
    fn take<const N: usize>(&mut self) -> [u8; N] {
        let (a, b) = self.0.split_at(N);
        self.0 = b;
        a.try_into().unwrap()
    }
}

/// How big a plant's model is.
pub struct Shape {
    /// Half its width.
    pub wide: f32,
    pub tall: f32,
    /// How high the crown's middle is, half its width and half its height.
    pub crown: Vec3,
}

/// A plant's model.
pub struct Model {
    pub mesh: Mesh,
    /// What the sun sees of it: half the sprays of leaves, each larger to make up for it,
    /// and the wood if it's a tree. A bush's twigs are lost in the shade of its leaves.
    pub shadow: Mesh,
    /// From far off, and its shadow there: a quarter of the sprays, and of the wood only what's tall.
    pub distant: Mesh,
    pub shape: Shape,
}

/// The shortest piece of a trunk, as a share of the tree.
const TRUNK: f32 = 0.03;

/// Leaves and wood in one mesh; wood has no place in the photograph, so its uv is below 0.
pub fn plant_mesh(bin: &[u8], tree: bool) -> Model {
    let mut r = Reader(bin);
    let [_, wide, tall, middle, crown_wide, crown_tall, _] = r.floats();
    let shape = Shape {
        wide,
        tall,
        crown: Vec3::new(middle, crown_wide, crown_tall),
    };
    let mut sheet = Sheet::default();
    for wood in [false, true] {
        let first = sheet.positions.len() as u32;
        let (vertices, count) = (u32::from_le_bytes(r.take()), u32::from_le_bytes(r.take()));
        for _ in 0..vertices {
            let [x, y, z, nx, ny, nz, a, b, c, sway] = r.floats();
            sheet.positions.push([x, y, z]);
            sheet.normals.push([nx, ny, nz]);
            sheet.more.push([sway, 1.0]);
            if wood {
                sheet.uvs.push([-1.0, -1.0]);
                sheet.colours.push([a, b, c, 0.75]);
            } else {
                sheet.uvs.push([a, b]);
                sheet.colours.push([1.0, 1.0, 1.0, c]);
            }
        }
        for _ in 0..count {
            sheet
                .indices
                .push(first + u16::from_le_bytes(r.take()) as u32);
        }
    }
    let light = sheet.thinned(tree);
    // `?try=twigs`, to compare: from far off it's no simpler than from a little way off.
    let distant = if crate::look::leaves_out("twigs") {
        light.clone()
    } else {
        // A trunk comes in several pieces, one above the other, and all of them have to stay: without the
        // upper ones a pine's crown hangs in the air, and without the lowest a birch has no foot.
        light.thinned(tree).with_tall_wood(tall * TRUNK)
    };
    Model {
        distant: distant.mesh(),
        shadow: light.mesh(),
        mesh: sheet.mesh(),
        shape,
    }
}

/// A worn boulder, about a metre across: a ball cut by a few planes.
pub fn boulder(seed: u32) -> Mesh {
    let mut mesh = Sphere::new(1.0).mesh().ico(4).unwrap();
    let cuts: Vec<(Vec3, f32)> = (0..11)
        .map(|i| {
            let r = |k| unit(seed * 31 + i, k);
            let d = Vec3::new(r(1) - 0.5, r(2) - 0.4, r(3) - 0.5).normalize();
            (d, 0.52 + 0.3 * r(4))
        })
        .collect();
    let mut count = 0;
    if let Some(bevy::mesh::VertexAttributeValues::Float32x3(points)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
    {
        for p in points.iter_mut() {
            let mut v = Vec3::from(*p);
            for &(d, r) in &cuts {
                let over = v.dot(d) - r;
                if over > 0.0 {
                    v -= d * over * 0.93;
                }
            }
            let bump = (v.x * 9.0 + seed as f32).sin() * (v.y * 11.0).sin() * (v.z * 8.0).cos();
            *p = (v * (1.0 + 0.03 * bump) * Vec3::new(0.8, 0.62, 0.7)).to_array();
        }
        count = points.len();
    }
    mesh.compute_normals();
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[99.0f32, 0.0]; count]);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![[1.0f32, 1.0, 0.0, 1.0]; count]);
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shadow_has_half_the_sprays_and_all_the_wood() {
        let mut sheet = Sheet::default();
        for card in 0..10 {
            for [x, y] in CARD {
                sheet.positions.push([x + card as f32 * 5.0, y, 0.0]);
                // The last two are wood.
                let uv = if card < 8 { [x, y] } else { [-1.0, -1.0] };
                sheet.uvs.push(uv);
            }
            sheet.close_card();
        }
        assert_eq!(sheet.thinned(false).indices.len(), 6 * 4);
        let thin = sheet.thinned(true);
        assert_eq!(thin.indices.len(), 6 * (4 + 2));
        // Its middle stays where it was.
        let [a, b] = [thin.indices[0], thin.indices[2]].map(|i| thin.positions[i as usize]);
        assert!((a[0] + b[0] - 11.0).abs() < 1e-5 && (b[0] - a[0]) > 1.2);
    }

    /// From the ground into its crown there's wood at every height, also from far off.
    #[test]
    fn a_distant_trunk_has_no_gap() {
        let trees: [(&str, &[u8], f32); 4] = [
            (
                "pine",
                include_bytes!("../../../assets/plants/pine.bin"),
                14.0,
            ),
            (
                "pine2",
                include_bytes!("../../../assets/plants/pine2.bin"),
                11.0,
            ),
            (
                "birch",
                include_bytes!("../../../assets/plants/birch.bin"),
                8.0,
            ),
            (
                "birch2",
                include_bytes!("../../../assets/plants/birch2.bin"),
                8.0,
            ),
        ];
        for (name, bin, crown) in trees {
            let mesh = plant_mesh(bin, true).distant;
            let places = mesh.attribute(Mesh::ATTRIBUTE_POSITION).unwrap();
            let places = places.as_float3().unwrap();
            let Some(bevy::mesh::VertexAttributeValues::Float32x2(uvs)) =
                mesh.attribute(Mesh::ATTRIBUTE_UV_0)
            else {
                panic!("no uvs");
            };
            let corners: Vec<_> = mesh.indices().unwrap().iter().collect();
            let wood = corners
                .as_chunks::<3>()
                .0
                .iter()
                .filter(|c| uvs[c[0]][0] < 0.0);
            let spans: Vec<(f32, f32)> = wood
                .map(|c| {
                    let y = c.map(|i| places[i][1]);
                    (y[0].min(y[1]).min(y[2]), y[0].max(y[1]).max(y[2]))
                })
                .collect();
            for step in 1..(crown / 0.25) as i32 {
                let y = step as f32 * 0.25;
                let any = spans.iter().any(|&(low, high)| low <= y && y <= high);
                assert!(any, "{name} has no trunk at {y} m");
            }
            println!("{name}: {} triangles of wood", spans.len());
        }
    }
}
