//! What the light is like, and how our shaders learn of it.

use super::{
    mirror::Mirror,
    plants::{Branches, Pace},
    skies::Skies,
    sky::UNIT,
};
use crate::{camera::MainCamera, drive::Drive, lake::Stirred, shaken::Shaken, world::TheRoad};
use bevy::{
    ecs::system::SystemParamItem,
    mesh::MeshVertexBufferLayoutRef,
    pbr::{
        ExtendedMaterial, MaterialExtension, MaterialExtensionKey, MaterialExtensionPipeline,
        MeshPipelineKey,
    },
    post_process::light_shafts::LightShafts,
    prelude::*,
    render::{
        render_resource::{
            AsBindGroup, AsBindGroupError, BindGroupBuilder, BindGroupLayout, BindGroupLayoutEntry,
            BindingType, Buffer, BufferBindingType, BufferDescriptor, BufferUsages, Face,
            RenderPipelineDescriptor, ShaderStages, SpecializedMeshPipelineError,
            UnpreparedBindingResource,
        },
        renderer::{RenderDevice, RenderQueue},
    },
};

/// In `PostUpdate`, the weather goes to everything that's lit. Set it before.
#[derive(SystemSet, Clone, PartialEq, Eq, Hash, Debug)]
pub struct WeatherSet;

pub struct WeatherPlugin;

impl Plugin for WeatherPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Weather>()
            .add_systems(PreStartup, prepare)
            .add_systems(
                PostUpdate,
                shine.in_set(WeatherSet).before(TransformSystems::Propagate),
            )
            .add_systems(
                PostUpdate,
                send.in_set(WeatherSet).after(TransformSystems::Propagate),
            );
    }
}

/// What the light is like. Whoever makes weather sets its own fields, each frame if it likes: the
/// sky, the land, the haze and everything lit follow. Nothing here moves the sun sideways, as the
/// shade of hills and woods is worked out for where it stands.
#[derive(Resource, Clone, Copy, Default, PartialEq, Debug)]
pub struct Weather {
    /// 0 the low sun, 0.4 it has just gone, 0.65 blue dusk, 1 night with a moon. From 1 back to 0
    /// makes a dawn.
    pub night: f32,
    /// 0 a fair evening, 1 a storm overhead: no sun, a grey sky, haze close by.
    pub cloud: f32,
    /// 0 dry, 1 soaked, with water standing on the road.
    pub wet: f32,
    /// Lightning: 1 is a bright one. Whoever sets it lets it fade.
    pub flash: f32,
    /// 0 those clouds are a storm's, 1 thin even ones at midday. Only the yardstick has them.
    pub dull: f32,
}

/// The same weather all the time, whatever the road says, and how hard it rains: on the yardstick and
/// on the race track.
#[derive(Resource, Clone, Copy)]
pub struct Always {
    pub weather: Weather,
    pub rain: f32,
}

impl Always {
    /// A dull day without a sun, and everything soaked: all of it at 1, a fair evening at 0. Enough
    /// rain for rings in the puddles, and too little for thunder.
    pub fn grey(much: f32) -> Self {
        Self {
            weather: Weather {
                night: 0.0,
                cloud: much,
                wet: much,
                flash: 0.0,
                dull: much,
            },
            rain: 0.3 * much,
        }
    }
}

impl Weather {
    /// From one value of `night` to another, softly.
    fn ease(&self, from: f32, to: f32) -> f32 {
        let t = ((self.night - from) / (to - from)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }

    /// The light from where the sun stands, late at night the moon's: `sun_light` in light.wesl.
    pub fn sun(&self) -> Vec3 {
        let day = Vec3::new(8.6, 4.9, 2.05)
            * Vec3::ONE.lerp(Vec3::new(0.75, 0.36, 0.16), self.ease(0.0, 0.4))
            * (1.0 - self.ease(0.15, 0.42));
        let moon = Vec3::new(0.26, 0.36, 0.56) * self.ease(0.62, 0.95);
        (day + moon) * (1.0 - self.cloud).powi(2)
    }
}

/// A material of ours that knows the weather: `Weather` in light.wesl is its binding 20.
pub type Lit<M> = ExtendedMaterial<M, Live>;

/// How many lamps reach our shaders.
const LAMPS: usize = 2;
/// The weather, then for each lamp: place and reach, direction and cone, colour and cone. Then your
/// car and where we look from, for the plants.
const NUMBERS: usize = CAR + 28;
const CAR: usize = 4 + LAMPS * 12;

/// One small buffer that all our materials share. Writing to it touches no material, so changing
/// the weather each frame costs nothing else.
#[derive(Resource, Asset, TypePath, Clone)]
pub struct Live(Buffer);

impl Live {
    pub fn lit<M: Material>(&self, base: M) -> Lit<M> {
        ExtendedMaterial {
            base,
            extension: self.clone(),
        }
    }
}

impl MaterialExtension for Live {
    /// In a mirror every triangle is the wrong way round. Bevy's own material sees to that itself,
    /// ours have it from here.
    fn specialize(
        _: &MaterialExtensionPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        key: MaterialExtensionKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if key.mesh_key.contains(MeshPipelineKey::INVERT_CULLING) {
            let side = &mut descriptor.primitive.cull_mode;
            *side = side.map(|side| match side {
                Face::Front => Face::Back,
                Face::Back => Face::Front,
            });
        }
        Ok(())
    }
}

impl AsBindGroup for Live {
    type Data = ();
    type Param = ();

    fn label() -> &'static str {
        "weather"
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
        output
            .binding_resources
            .push((20, UnpreparedBindingResource::Buffer(self.0.clone())));
        Ok(())
    }

    fn bind_group_layout_entries(_: &RenderDevice, _: bool) -> Vec<BindGroupLayoutEntry> {
        vec![BindGroupLayoutEntry {
            binding: 20,
            visibility: ShaderStages::VERTEX_FRAGMENT,
            ty: BindingType::Buffer {
                ty: BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }]
    }
}

pub fn prepare(mut commands: Commands, device: Res<RenderDevice>) {
    commands.insert_resource(Live(device.create_buffer(&BufferDescriptor {
        label: Some("weather"),
        size: (NUMBERS * 4) as u64,
        usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })));
}

/// The weather, and the first spot lights that are on, to every shader of ours.
fn send(
    weather: Res<Weather>,
    live: Res<Live>,
    queue: Res<RenderQueue>,
    (spots, eye): (
        Query<(&SpotLight, &GlobalTransform)>,
        Single<&GlobalTransform, With<MainCamera>>,
    ),
    (drive, lake, road): (Res<Drive>, Res<Stirred>, Res<TheRoad>),
    (tree, mirror, branches, time): (Res<Shaken>, Res<Mirror>, Res<Branches>, Res<Time>),
    (mut pace, mut without): (Local<Pace>, Local<Option<[bool; 2]>>),
) {
    let [no_cloud, dry] =
        *without.get_or_insert_with(|| ["nocloud", "nowet"].map(super::leaves_out));
    let mut numbers = [0.0f32; NUMBERS];
    let Weather {
        night,
        cloud,
        wet,
        flash,
        dull,
    } = *weather;
    let cloud = if no_cloud { 0.0 } else { cloud };
    let wet = if dry { 0.0 } else { wet };
    numbers[..4].copy_from_slice(&[night, cloud, wet, flash]);
    let on = spots.iter().filter(|(spot, _)| spot.intensity > 0.0);
    for ((spot, at), out) in on.zip(numbers[4..CAR].chunks_mut(12)) {
        // As Bevy does it for its own materials.
        let scale = 1.0 / (spot.inner_angle.cos() - spot.outer_angle.cos()).max(1e-4);
        let colour =
            spot.color.to_linear().to_vec3() * spot.intensity / (4.0 * std::f32::consts::PI * UNIT);
        out[..4].copy_from_slice(&at.translation().extend(spot.range.powi(-2)).to_array());
        out[4..8].copy_from_slice(&at.forward().extend(scale).to_array());
        out[8..].copy_from_slice(&colour.extend(-spot.outer_angle.cos() * scale).to_array());
    }
    // The faster it goes, the longer the grass behind it takes to stand up again, in metres.
    let (car, bent) = (drive.pose(), (drive.car.vel.length() * 0.2).clamp(0.4, 4.0));
    numbers[CAR..CAR + 4].copy_from_slice(&car.translation.extend(bent).to_array());
    numbers[CAR + 4..CAR + 8].copy_from_slice(&car.forward().extend(lake.foam).to_array());
    numbers[CAR + 8..CAR + 12].copy_from_slice(&lake.ring());
    numbers[CAR + 12..CAR + 16].copy_from_slice(&tree.lean());
    numbers[CAR + 16..CAR + 20].copy_from_slice(&eye.translation().extend(branches.0).to_array());
    if let Some(plane) = &mirror.plane {
        numbers[CAR + 20..CAR + 24].copy_from_slice(&plane.numbers());
    }
    numbers[CAR + 24] = dull;
    numbers[CAR + 25] = road.sky_turned();
    numbers[CAR + 26] = pace.over(eye.translation(), time.delta_secs());
    let bytes: Vec<u8> = numbers.iter().flat_map(|n| n.to_le_bytes()).collect();
    queue.write_buffer(&live.0, 0, &bytes);
}

/// Does for Bevy's own materials what light.wesl does for ours.
fn shine(
    weather: Res<Weather>,
    camera: Single<
        (
            &mut DistanceFog,
            &mut EnvironmentMapLight,
            Option<&mut LightShafts>,
        ),
        With<MainCamera>,
    >,
    (mut skies, mut images): (ResMut<Skies>, ResMut<Assets<Image>>),
    mut sun: Single<&mut DirectionalLight>,
    mut last: Local<Option<Weather>>,
) {
    if *last == Some(*weather) && !skies.is_coming() {
        return;
    }
    *last = Some(*weather);
    let (mut fog, mut sky, shafts) = camera.into_inner();
    let Weather {
        night,
        cloud,
        flash,
        dull,
        ..
    } = *weather;
    // As `through` in light.wesl.
    let through = 1.0 + 3.0 * dull;
    let left = (Vec3::new(-4.1, -3.5, -2.75) * night).exp();

    fog.directional_light_color = Color::linear_rgba(
        1.0,
        0.75,
        0.5,
        0.12 * (1.0 - weather.ease(0.0, 0.4)) * (1.0 - cloud),
    );
    let air = Vec3::new(0.33, 0.31, 0.34) * 0.8 * left * (1.0 - 0.55 * cloud) * (1.0 + 1.6 * dull)
        + Vec3::new(0.7, 0.8, 1.0) * flash;
    fog.color = Color::linear_rgb(air.x, air.y, air.z);
    fog.falloff = FogFalloff::Exponential {
        density: 0.0010 * (1.0 + 3.2 * cloud * cloud * (1.0 - dull)),
    };

    // A dull day comes bit by bit. The grey one doesn't: it's dim by then, so nobody sees it change.
    let mirrored = if dull <= 0.5 && (night > 0.45 || cloud > 0.6) {
        skies.grey.clone()
    } else {
        skies.by(dull, &mut images)
    };
    if sky.specular_map != mirrored.1 {
        (sky.diffuse_map, sky.specular_map) = mirrored;
    }
    sky.intensity =
        UNIT * (left.dot(Vec3::splat(1.0 / 3.0)) * (1.0 - 0.8 * cloud) * through + 2.0 * flash);
    let light = weather.sun();
    let most = light.max_element().max(1e-4);
    sun.illuminance = most * UNIT;
    sun.color = Color::linear_rgb(light.x / most, light.y / most, light.z / most);
    if let Some(mut shafts) = shafts {
        shafts.intensity = 1.6 * (1.0 - weather.ease(0.1, 0.4)) * (1.0 - cloud);
    }
}
