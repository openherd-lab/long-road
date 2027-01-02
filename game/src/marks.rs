//! What tyres leave: dark marks where they slide, soil from the verge, smoke, and dust off the road.

mod puffs;
mod steam;
mod wisp;

pub use self::puffs::Puffs;
use self::puffs::{BREATHS, Breath, PUFFS, PuffMesh, STEAMS, Steam, rewind, show, throw};
use crate::{
    drive::{Drive, DriveSet},
    early::{Early, Turn},
    world::TheRoad,
};
use bevy::{
    asset::RenderAssetUsages,
    camera::visibility::NoFrustumCulling,
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use car::Wheel;
use road::Surface;

pub struct MarksPlugin;

impl Plugin for MarksPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Marks>()
            .init_resource::<Puffs>()
            .init_resource::<Breath>()
            .init_resource::<Steam>()
            .add_systems(Startup, spawn)
            .add_systems(
                Update,
                (
                    mark,
                    (rewind, throw, steam::steam, steam::breath, show).chain(),
                    rest,
                )
                    .after(DriveSet),
            );
    }
}

/// Pieces of tyre mark kept; the oldest go first.
const PIECES: usize = 600;

#[derive(Component)]
struct MarkMesh;

#[derive(Resource)]
struct Marks {
    positions: Vec<[f32; 3]>,
    colours: Vec<[f32; 4]>,
    next: usize,
    /// Each wheel's last edge while it leaves something.
    last: [Option<Edge>; 4],
}

/// Across the tyre: left, right, and what it leaves there, with how much of it as the fourth.
#[derive(Clone, Copy)]
struct Edge {
    left: Vec3,
    right: Vec3,
    colour: [f32; 4],
}

const RUBBER: [f32; 3] = [0.012, 0.011, 0.010];
const SOIL: [f32; 3] = [0.036, 0.021, 0.011];

/// What wheel `i` leaves on the road now, how much, and how long a piece of it is at least.
fn leaves(i: usize, wheel: &Wheel, surface: Surface) -> Option<([f32; 4], f32)> {
    if wheel.load < 200.0 || surface == Surface::Grass {
        return None;
    }
    let dark = ((wheel.skid - 1.2) * 0.25).clamp(0.0, 0.75);
    if dark > 0.0 {
        let [r, g, b] = RUBBER;
        return Some(([r, g, b, dark], 0.25));
    }
    // The rear wheels roll in the tracks of the front ones.
    let soil = wheel.soil * 0.9;
    if i < 2 || soil < 0.02 || surface != Surface::Asphalt {
        return None;
    }
    let [r, g, b] = SOIL;
    Some(([r, g, b, soil], 0.6))
}

impl Default for Marks {
    fn default() -> Self {
        Self {
            positions: vec![[0.0; 3]; PIECES * 4],
            colours: vec![[0.0; 4]; PIECES * 4],
            next: 0,
            last: [None; 4],
        }
    }
}

impl Marks {
    fn add(&mut self, from: Edge, to: Edge) {
        let k = self.next * 4;
        self.next = (self.next + 1) % PIECES;
        self.positions[k..k + 4]
            .copy_from_slice(&[from.left, from.right, to.left, to.right].map(|p| p.to_array()));
        self.colours[k..k + 4].copy_from_slice(&[from.colour, from.colour, to.colour, to.colour]);
    }
}

fn quads(count: usize) -> Mesh {
    let indices = (0..count as u32)
        .flat_map(|i| [0, 1, 2, 2, 1, 3].map(|k| i * 4 + k))
        .collect();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vec![[0.0f32; 3]; count * 4])
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0f32, 1.0, 0.0]; count * 4])
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_UV_0,
        [[0.0f32, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]].repeat(count),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vec![[0.0f32; 4]; count * 4])
    .with_inserted_indices(Indices::U32(indices))
}

/// White, and clearer towards its edge.
fn soft_ball() -> Image {
    const SIZE: u32 = 32;
    let pixels = (0..SIZE * SIZE)
        .flat_map(|i| {
            let p = Vec2::new((i % SIZE) as f32 + 0.5, (i / SIZE) as f32 + 0.5) / SIZE as f32 * 2.0
                - 1.0;
            let soft = (1.0 - p.length()).clamp(0.0, 1.0);
            let alpha = soft * soft * (3.0 - 2.0 * soft) * 255.0;
            [255, 255, 255, alpha as u8]
        })
        .collect();
    square(SIZE, pixels)
}

fn square(size: u32, pixels: Vec<u8>) -> Image {
    Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

fn spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let bare = (
        NoFrustumCulling,
        NotShadowCaster,
        Visibility::Hidden,
        Transform::default(),
    );
    commands.spawn((
        MarkMesh,
        Mesh3d(meshes.add(quads(PIECES))),
        MeshMaterial3d(materials.add(StandardMaterial {
            perceptual_roughness: 0.75,
            alpha_mode: AlphaMode::Blend,
            depth_bias: 40.0,
            cull_mode: None,
            ..default()
        })),
        bare.clone(),
    ));
    let mut soft = |shape: Image| StandardMaterial {
        base_color_texture: Some(images.add(shape)),
        perceptual_roughness: 1.0,
        reflectance: 0.0,
        alpha_mode: AlphaMode::Blend,
        cull_mode: None,
        ..default()
    };
    let wisps = square(wisp::SIZE, wisp::pixels());
    for (which, most, shape) in [
        (PuffMesh::Dirt, PUFFS, soft_ball()),
        (PuffMesh::Breath, BREATHS, wisps.clone()),
        (PuffMesh::Steam, STEAMS, wisps),
    ] {
        commands.spawn((
            which,
            Mesh3d(meshes.add(quads(most))),
            MeshMaterial3d(materials.add(soft(shape))),
            NotShadowReceiver,
            bare.clone(),
        ));
    }
}

/// Both are drawn early, empty, so that their shaders are ready before the first slide. Then they cost
/// nothing until needed.
fn rest(
    early: Early,
    marks: Res<Marks>,
    (puffs, breath, steam): (Res<Puffs>, Res<Breath>, Res<Steam>),
    mut drawn: Query<(&mut Visibility, Option<&PuffMesh>), Or<(With<MarkMesh>, With<PuffMesh>)>>,
) {
    if early.begins(Turn::Marks) {
        for (mut visible, _) in &mut drawn {
            *visible = Visibility::Visible;
        }
    }
    if !early.ends(Turn::Marks) {
        return;
    }
    for (mut visible, which) in &mut drawn {
        let used = match which {
            None => marks.colours.iter().any(|c| c[3] > 0.0),
            Some(PuffMesh::Dirt) => puffs.any(),
            Some(PuffMesh::Breath) => breath.0.any(),
            Some(PuffMesh::Steam) => steam.0.any(),
        };
        if !used {
            *visible = Visibility::Hidden;
        }
    }
}

fn mark(
    drive: Res<Drive>,
    road: Res<TheRoad>,
    mut marks: ResMut<Marks>,
    drawn: Single<(&Mesh3d, &mut Visibility), With<MarkMesh>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let (mesh, mut visible) = drawn.into_inner();
    let marks = &mut *marks;
    let mut changed = false;
    let side = drive.car.vel.cross(Vec3::Y).normalize_or(Vec3::X) * 0.09;
    for (i, wheel) in drive.car.wheels.iter().enumerate() {
        let ground = road.0.ground(wheel.contact.x, wheel.contact.z);
        let Some((colour, long)) = leaves(i, wheel, ground.surface) else {
            marks.last[i] = None;
            continue;
        };
        let at = wheel.contact.with_y(ground.height + 0.012);
        let now = Edge {
            left: at - side,
            right: at + side,
            colour,
        };
        let Some(last) = marks.last[i] else {
            let [r, g, b, _] = colour;
            let colour = [r, g, b, 0.0];
            marks.last[i] = Some(Edge { colour, ..now });
            continue;
        };
        let far = last.left.distance_squared(now.left);
        if far < long * long {
            continue;
        }
        marks.last[i] = Some(now);
        // A jump (put back on the road) isn't a mark.
        if far > 9.0 {
            continue;
        }
        marks.add(last, now);
        changed = true;
    }
    if changed {
        *visible = Visibility::Visible;
    }
    if changed && let Some(mut mesh) = meshes.get_mut(&mesh.0) {
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, marks.positions.clone());
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, marks.colours.clone());
    }
}
