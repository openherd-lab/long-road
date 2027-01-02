//! Bent cars, drawn. The physics of a crash moves a coarse grid of points in a car; the graphics
//! card takes the fine metal along (`bent.wesl`), and its shadow. Every car's material can do that
//! from the start, so nothing has to be compiled in the moment of a crash. A car nobody has hit
//! skips it, and one that isn't bending just now sends nothing.

use crate::dents::MOST_FALLEN;
use bevy::{
    asset::embedded_asset,
    ecs::system::SystemParamItem,
    mesh::MeshTag,
    pbr::{ExtendedMaterial, MaterialExtension},
    prelude::*,
    render::{
        render_resource::{
            AsBindGroup, AsBindGroupError, BindGroupBuilder, BindGroupLayout, BindGroupLayoutEntry,
            BindingType, Buffer, BufferBindingType, BufferDescriptor, BufferUsages, FilterMode,
            Sampler, SamplerBindingType, SamplerDescriptor, ShaderStages, Texture,
            TextureSampleType, TextureViewDescriptor, TextureViewDimension,
            UnpreparedBindingResource,
        },
        renderer::{RenderDevice, RenderQueue},
    },
    shader::{ShaderRef, load_shader_library},
};
use wreck::{ACROSS, ALONG, POINTS, UP, Wreck};

/// Points across, up and along: x fastest, then y, then z.
const GRID: [usize; 3] = [ACROSS, UP, ALONG];
/// You and the others.
const CARS: usize = 1 + ::traffic::COUNT;
/// And bumpers that lie on the road.
const SLOTS: usize = CARS + MOST_FALLEN;

const VEC4: usize = 16;
/// What comes before the points: the two corners of the grid, what the windows need to know, how
/// dirty your car is, and from where each side of what it mirrors was drawn.
const HEAD: usize = 4 + 6;
const BINDING: u32 = 100;

/// What cars are painted and made of.
pub type CarMaterial = ExtendedMaterial<StandardMaterial, Bends>;

/// One buffer for all cars, shared by all their materials.
#[derive(Resource, Asset, TypePath, Clone)]
pub struct Bends {
    buffer: Buffer,
    /// What stands round your car: see surroundings.rs.
    round: Texture,
    sampler: Sampler,
}

pub struct BendPlugin;

impl Plugin for BendPlugin {
    fn build(&self, app: &mut App) {
        load_shader_library!(app, "around.wesl");
        load_shader_library!(app, "beads.wesl");
        load_shader_library!(app, "bent.wesl");
        load_shader_library!(app, "stuff.wesl");
        load_shader_library!(app, "tail_lamp.wesl");
        load_shader_library!(app, "torn.wesl");
        load_shader_library!(app, "surroundings.wesl");
        embedded_asset!(app, "bent_car.wesl");
        embedded_asset!(app, "bent_shadow.wesl");
        app.add_plugins(MaterialPlugin::<CarMaterial>::default())
            .add_systems(PreStartup, prepare);
    }
}

fn prepare(mut commands: Commands, device: Res<RenderDevice>, queue: Res<RenderQueue>) {
    let buffer = device.create_buffer(&BufferDescriptor {
        label: Some("bent cars"),
        size: ((HEAD + SLOTS * POINTS) * VEC4) as u64,
        usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    // In the spare numbers: how high the bumpers sit.
    let [front, rear] = crate::car_body::BUMPERS.map(|at| at.y);
    queue.write_buffer(
        &buffer,
        0,
        &bytes(&[
            Wreck::LOW.extend(front),
            Wreck::HIGH.extend(rear),
            Vec4::ZERO,
            Vec4::ZERO,
            Vec4::ZERO,
            Vec4::ZERO,
            Vec4::ZERO,
            Vec4::ZERO,
            Vec4::ZERO,
            Vec4::ZERO,
        ]),
    );
    commands.insert_resource(Bends {
        buffer,
        round: super::surroundings::cube(&device),
        sampler: device.create_sampler(&SamplerDescriptor {
            mag_filter: FilterMode::Linear,
            min_filter: FilterMode::Linear,
            ..default()
        }),
    });
}

fn bytes(numbers: &[Vec4]) -> Vec<u8> {
    let each = numbers.iter().flat_map(|v| v.to_array());
    each.flat_map(f32::to_le_bytes).collect()
}

impl Bends {
    pub fn on(&self, base: StandardMaterial) -> CarMaterial {
        ExtendedMaterial {
            base,
            extension: self.clone(),
        }
    }

    /// The slot of a bumper on the road.
    pub fn fallen(which: usize) -> usize {
        CARS + which
    }

    /// Tells the windows of the rain and the wipers: see glass.rs.
    pub fn wet(&self, queue: &RenderQueue, glass: Vec4) {
        queue.write_buffer(&self.buffer, (2 * VEC4) as u64, &bytes(&[glass]));
    }

    /// Tells the paint of your car how much dust and mud is on it: see dirt.rs.
    pub fn soil(&self, queue: &RenderQueue, [dust, mud]: [f32; 2]) {
        let dirt = [dust, mud].map(f32::to_le_bytes);
        queue.write_buffer(&self.buffer, (3 * VEC4) as u64, dirt.as_flattened());
    }

    /// Tells your car which way it looks, for what it mirrors: see surroundings.rs.
    pub fn head(&self, queue: &RenderQueue, ahead: Vec2) {
        let ahead = ahead.to_array().map(f32::to_le_bytes);
        queue.write_buffer(&self.buffer, (3 * VEC4 + 8) as u64, ahead.as_flattened());
    }

    /// And from where each side of that was drawn, along x and z from where the car is now, and which
    /// way the car looked then.
    pub fn drawn(&self, queue: &RenderQueue, sides: &[Vec4; 6]) {
        queue.write_buffer(&self.buffer, (4 * VEC4) as u64, &bytes(sides));
    }

    pub fn cube(&self) -> &Texture {
        &self.round
    }

    /// Sends how far each point of car `slot` (0 is you) has moved. Only when that has changed.
    pub fn send(&self, queue: &RenderQueue, slot: usize, moved: &[Vec3; POINTS]) {
        let from = (HEAD + slot * POINTS) * VEC4;
        queue.write_buffer(&self.buffer, from as u64, &bytes(&with_strain(moved)));
    }
}

/// Parts of a car that don't just bend with the rest.
#[derive(Clone, Copy)]
pub enum Part {
    Body,
    FrontBumper,
    RearBumper,
    /// Gone once the metal round it has moved far enough: see `lost` in `bent.wesl`.
    Lamp,
}

/// What says to a mesh that it's this part of car `slot`, and whether that's bent.
pub fn tag(slot: usize, part: Part, bent: bool) -> MeshTag {
    let whole = u32::from(!bent) << 16;
    MeshTag::new((slot as u32 + 1) | ((part as u32) << 8) | whole)
}

/// The same, without these pieces of its nose and its wings: see `dents/brittle.rs`.
pub fn without(MeshTag { value, .. }: MeshTag, snapped: [bool; 5]) -> MeshTag {
    let bits = snapped.iter().enumerate();
    MeshTag::new(bits.fold(value, |tag, (i, off)| tag | u32::from(*off) << (17 + i)))
}

/// Metres between the points.
fn cell() -> Vec3 {
    (Wreck::HIGH - Wreck::LOW) / Vec3::from(GRID.map(|n| (n - 1) as f32))
}

/// Adds how much the metal round each point is squeezed or torn: 0 not at all, 1 a third or more.
fn with_strain(moved: &[Vec3; POINTS]) -> [Vec4; POINTS] {
    let steps = [1, GRID[0], GRID[0] * GRID[1]];
    let size = cell().to_array();
    std::array::from_fn(|i| {
        let place = [i % GRID[0], i / GRID[0] % GRID[1], i / steps[2]];
        let mut most = 0.0f32;
        for axis in 0..3 {
            let mut look = |k: usize| most = most.max(moved[i].distance(moved[k]) / size[axis]);
            if place[axis] > 0 {
                look(i - steps[axis]);
            }
            if place[axis] + 1 < GRID[axis] {
                look(i + steps[axis]);
            }
        }
        moved[i].extend(((most - 0.02) * 3.0).clamp(0.0, 1.0))
    })
}

impl MaterialExtension for Bends {
    fn vertex_shader() -> ShaderRef {
        "embedded://long_detour/look/bent_car.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        "embedded://long_detour/look/bent_car.wesl".into()
    }
    fn prepass_vertex_shader() -> ShaderRef {
        "embedded://long_detour/look/bent_shadow.wesl".into()
    }
}

impl AsBindGroup for Bends {
    type Data = ();
    type Param = ();

    fn label() -> &'static str {
        "bent cars"
    }

    fn bind_group_data(&self) {}

    fn build_bind_group(
        &self,
        _: &BindGroupLayout,
        _: &RenderDevice,
        _: &mut SystemParamItem<'_, '_, ()>,
        _: bool,
        output: &mut BindGroupBuilder,
    ) -> Result<(), AsBindGroupError> {
        let whole = UnpreparedBindingResource::Buffer(self.buffer.clone());
        let round = self.round.create_view(&TextureViewDescriptor {
            dimension: Some(TextureViewDimension::Cube),
            ..default()
        });
        output.binding_resources.extend([
            (BINDING, whole),
            (
                BINDING + 1,
                UnpreparedBindingResource::TextureView(TextureViewDimension::Cube, round),
            ),
            (
                BINDING + 2,
                UnpreparedBindingResource::Sampler(
                    SamplerBindingType::Filtering,
                    self.sampler.clone(),
                ),
            ),
        ]);
        Ok(())
    }

    fn bind_group_layout_entries(_: &RenderDevice, _: bool) -> Vec<BindGroupLayoutEntry> {
        let entry = |binding, ty| BindGroupLayoutEntry {
            binding,
            visibility: ShaderStages::VERTEX_FRAGMENT,
            ty,
            count: None,
        };
        let buffer = BindingType::Buffer {
            ty: BufferBindingType::Storage { read_only: true },
            has_dynamic_offset: false,
            min_binding_size: None,
        };
        let round = BindingType::Texture {
            sample_type: TextureSampleType::Float { filterable: true },
            view_dimension: TextureViewDimension::Cube,
            multisampled: false,
        };
        vec![
            entry(BINDING, buffer),
            entry(BINDING + 1, round),
            entry(
                BINDING + 2,
                BindingType::Sampler(SamplerBindingType::Filtering),
            ),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_is_squeezed_is_strained() {
        // A car that is moved as a whole isn't bent.
        let all = with_strain(&[Vec3::X; POINTS]);
        assert!(all.iter().all(|p| p.w == 0.0));
        // Its nose pushed in: strained there, not at the tail.
        let mut moved = [Vec3::ZERO; POINTS];
        moved[..15].fill(Vec3::Z * 0.4);
        let all = with_strain(&moved);
        assert!(all[..30].iter().all(|p| p.w > 0.9));
        assert!(all[30..].iter().all(|p| p.w == 0.0));
    }
}
