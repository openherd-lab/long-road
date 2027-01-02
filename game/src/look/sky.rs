//! The sun, the sky, the haze, and how the camera turns light into a picture.

use super::{
    bloom, photo, skies,
    weather::{Lit, Live},
};
use crate::{
    beside::asset,
    camera::MainCamera,
    drive::{Drive, DriveSet},
    early::Early,
    quality::{Has, Quality},
    world::TheRoad,
};
use bevy::{
    anti_alias::fxaa::Fxaa,
    asset::embedded_asset,
    camera::{
        Hdr,
        visibility::{NoFrustumCulling, RenderLayers},
    },
    core_pipeline::{core_3d::OnePass, tonemapping::Tonemapping},
    diagnostic::FrameCount,
    light::{
        CascadeShadowConfig, CascadeShadowConfigBuilder, DirectionalLightShadowMap,
        NotShadowCaster, NotShadowReceiver, ShadowFilteringMethod,
    },
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    post_process::{bloom::Bloom, light_shafts::LightShafts},
    prelude::*,
    render::{
        render_resource::{AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError},
        view::ColorGrading,
    },
    shader::ShaderRef,
};

/// From the ground to the sun, the same in every mile: 9 degrees up, 35 to the left of -Z. It's
/// where the photographed sun is, so `tools/sky.py` and `light.wesl` have it too.
pub fn sun_direction() -> Vec3 {
    Vec3::new(-0.56651, 0.15643, -0.80907)
}

/// Times this, 1.0 in `light.wesl` is the candela and lux that Bevy's own materials use.
pub const UNIT: f32 = 800.0;

pub struct SkyPlugin;

impl Plugin for SkyPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "sky.wesl");
        app.init_resource::<SkyPhoto>()
            .add_plugins(MaterialPlugin::<Lit<SkyMaterial>>::default())
            .insert_resource(ClearColor(Color::srgb(0.80, 0.66, 0.54)))
            // Everything that isn't the sun's comes from the sky's cube maps.
            .insert_resource(GlobalAmbientLight::NONE)
            .add_systems(Startup, (spawn_sun, spawn_dome, dress_camera))
            .add_systems(Update, smooth_edges.run_if(resource_changed::<Quality>))
            .add_systems(Update, (sharpen, bloom::follow).after(DriveSet))
            .add_systems(Update, open_eyes.run_if(|early: Early| early.second()))
            .add_systems(
                PostUpdate,
                (
                    follow_camera.before(TransformSystems::Propagate),
                    ready_shafts
                        .after(TransformSystems::Propagate)
                        .run_if(|frame: Res<FrameCount>| frame.0 <= WARMS),
                ),
            );
    }
}

/// How fine the sun's shadows are.
fn sharpen(
    (quality, drive): (Res<Quality>, Res<Drive>),
    mut map: ResMut<DirectionalLightShadowMap>,
    mut sun: Single<&mut CascadeShadowConfig>,
    mut last: Local<Option<Has>>,
) {
    let has = quality.at(drive.grey());
    if last.replace(has) == Some(has) {
        return;
    }
    **sun = shadows(has);
    map.size = if super::leaves_out("map512") {
        512
    } else if super::leaves_out("map2048") {
        2048
    } else {
        has.shadows
    };
}

/// What's on this layer isn't drawn, but casts a shadow: a simple shape for something fine.
pub const ONLY_SHADOWS: usize = 5;

/// `shadows_end` in light.wesl is where the baked shadows take over.
fn shadows(has: Has) -> CascadeShadowConfig {
    CascadeShadowConfigBuilder {
        // A second one draws everything near it twice.
        num_cascades: has.maps,
        maximum_distance: has.shaded,
        first_cascade_far_bound: if has.maps == 1 { has.shaded } else { 45.0 },
        ..default()
    }
    .build()
}

fn spawn_sun(mut commands: Commands, quality: Res<Quality>, drive: Res<Drive>) {
    commands.spawn((
        DirectionalLight {
            color: Color::linear_rgb(1.0, 0.57, 0.24),
            illuminance: 8.6 * UNIT,
            shadow_maps_enabled: !super::leaves_out("noshadow"),
            shadow_depth_bias: 0.04,
            shadow_normal_bias: 1.2,
            ..default()
        },
        shadows(quality.at(drive.grey())),
        Transform::default().looking_to(-sun_direction(), Vec3::Y),
        RenderLayers::from_layers(&[0, ONLY_SHADOWS, super::surroundings::YOURS]),
    ));
}

fn dress_camera(
    mut commands: Commands,
    camera: Single<(Entity, &mut Camera), With<MainCamera>>,
    mut images: ResMut<Assets<Image>>,
    (quality, drive, road): (Res<Quality>, Res<Drive>, Res<TheRoad>),
) {
    let (camera, mut eye) = camera.into_inner();
    eye.is_active = false;
    let mut grading = ColorGrading::default();
    grading.global.exposure = 0.0;
    grading.global.post_saturation = 1.08;

    let skies = skies::skies(&mut images, road.sky_turned());
    commands.entity(camera).insert((
        Hdr,
        // Or the picture would go to memory and back between what's solid and what's see-through.
        OnePass,
        // One look at the shadow map per pixel. The others take nine.
        ShadowFilteringMethod::Hardware2x2,
        Tonemapping::TonyMcMapface,
        grading,
        bloom::at(drive.grey()),
        // From our own Bevy.
        LightShafts {
            direction_to_light: sun_direction(),
            intensity: 1.6,
            tint: Color::linear_rgb(1.0, 0.80, 0.55),
            threshold: 3.0,
            source_radius: 0.35,
            length: 0.6,
            // `picture.wesl` says how much, by how far off it is: there's little air before the car.
            share_in_alpha: true,
            ..default()
        },
        // For what Bevy's own materials draw: the same haze as `hazed` in light.wesl, near enough.
        DistanceFog {
            color: Color::linear_rgb(0.33 * 0.8, 0.31 * 0.8, 0.34 * 0.8),
            directional_light_color: Color::linear_rgba(1.0, 0.75, 0.5, 0.12),
            directional_light_exponent: 6.0,
            falloff: FogFalloff::Exponential { density: 0.0010 },
        },
        EnvironmentMapLight {
            diffuse_map: skies.fair.0.clone(),
            specular_map: skies.fair.1.clone(),
            intensity: UNIT,
            ..default()
        },
    ));
    commands.insert_resource(skies);
    if !quality.has().four_samples {
        commands.entity(camera).insert((Msaa::Off, Fxaa::default()));
    }
    leave_out(commands.entity(camera));
}

/// Going down to one sample waits for the next start: every shader is made anew for it, and what's
/// drawn with them would be missing for a moment, just where the computer is too slow already.
fn smooth_edges(
    mut commands: Commands,
    quality: Res<Quality>,
    camera: Single<(Entity, &Msaa), With<MainCamera>>,
) {
    let (camera, now) = *camera;
    if quality.has().four_samples && *now == Msaa::Off && !super::leaves_out("nomsaa") {
        commands
            .entity(camera)
            .insert(Msaa::Sample4)
            .remove::<Fxaa>();
    }
}

/// What `?try=` takes from the picture, to see what it costs.
fn leave_out(mut camera: EntityCommands) {
    if super::leaves_out("noshafts") {
        camera.remove::<LightShafts>();
    }
    if super::leaves_out("nobloom") {
        camera.remove::<Bloom>();
    }
    if super::leaves_out("nomsaa") {
        camera.insert(Msaa::Off);
    }
    if super::leaves_out("fxaa") {
        camera.insert(Fxaa::default());
    }
}

/// So many frames the sun's shafts are drawn whether it's in view or not, and too faint to see.
const WARMS: u32 = 8;

/// The engine asks for the shafts' shaders only when the sun first comes near the view. They take the
/// whole picture and hand it on, so until they were compiled it was black, in the middle of a drive.
/// Here that's done behind the loading page.
fn ready_shafts(
    frame: Res<FrameCount>,
    camera: Single<(&mut LightShafts, &GlobalTransform), With<MainCamera>>,
    mut strong: Local<Option<f32>>,
) {
    const FAINT: f32 = 1e-6;
    let (mut shafts, eye) = camera.into_inner();
    if frame.0 < WARMS {
        if shafts.intensity != FAINT {
            *strong = Some(shafts.intensity);
        }
        shafts.direction_to_light = eye.forward().into();
        shafts.intensity = FAINT;
    } else if let Some(strong) = strong.take() {
        shafts.direction_to_light = sun_direction();
        // Unless the weather has changed it since.
        if shafts.intensity == FAINT {
            shafts.intensity = strong;
        }
    }
}

/// The camera sees nothing in the very first frame: the sky's light isn't on the graphics card yet,
/// and every material would have a shader made without it, for that frame alone.
fn open_eyes(mut eye: Single<&mut Camera, With<MainCamera>>) {
    eye.is_active = true;
}

/// The evening's photograph: the dome shows it and the lake mirrors it.
#[derive(Resource)]
pub struct SkyPhoto(pub Handle<Image>);

impl FromWorld for SkyPhoto {
    fn from_world(world: &mut World) -> Self {
        let photo = photo::plain(asset!("sky.webp"));
        Self(world.resource_mut::<Assets<Image>>().add(photo))
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct SkyMaterial {
    #[texture(0)]
    #[sampler(1)]
    photo: Handle<Image>,
    /// An overcast day's. How much of which is seen goes by how dull the weather is.
    #[texture(2)]
    dull: Handle<Image>,
}

impl Material for SkyMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://long_detour/look/sky.wesl".into()
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        // Seen from inside.
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

#[derive(Component)]
struct Dome;

fn spawn_dome(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<Lit<SkyMaterial>>>,
    mut images: ResMut<Assets<Image>>,
    photo: Res<SkyPhoto>,
    live: Res<Live>,
) {
    commands.spawn((
        Dome,
        RenderLayers::layer(super::surroundings::SKY),
        Mesh3d(meshes.add(Sphere::new(5000.0).mesh().uv(32, 16))),
        MeshMaterial3d(materials.add(live.lit(SkyMaterial {
            photo: photo.0.clone(),
            dull: images.add(photo::untinted(asset!("grey_sky.webp"))),
        }))),
        NoFrustumCulling,
        NotShadowCaster,
        NotShadowReceiver,
    ));
}

fn follow_camera(
    camera: Single<&Transform, (With<MainCamera>, Without<Dome>)>,
    mut dome: Single<&mut Transform, With<Dome>>,
) {
    dome.translation = camera.translation;
}
