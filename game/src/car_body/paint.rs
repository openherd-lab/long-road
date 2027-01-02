//! What cars are made of.

use super::{
    model::{Which, which},
    parts::Material,
};
use crate::look::{Bends, CarMaterial, Cracks, GlassMaterial};
use bevy::prelude::*;

/// Yours is the first.
pub const PAINTS: [(f32, f32, f32); 7] = [
    (0.13, 0.46, 0.62),
    (0.42, 0.05, 0.04),
    (0.62, 0.58, 0.48),
    (0.09, 0.16, 0.09),
    (0.55, 0.33, 0.06),
    (0.30, 0.32, 0.34),
    (0.05, 0.06, 0.13),
];
/// The second colour of a camper.
pub const CREAM: Color = Color::srgb(0.80, 0.76, 0.66);

pub const LENS_GLOW: LinearRgba = LinearRgba::rgb(1.0, 0.85, 0.6);
pub const TAIL_GLOW: LinearRgba = LinearRgba::rgb(1.0, 0.014, 0.018);
const AMBER_GLOW: LinearRgba = LinearRgba::rgb(5.0, 1.15, 0.02);
/// How bright, driving and braking. They are never quite dark: it's evening.
pub const GLASS: [f32; 2] = [0.05, 1.6];
pub const BULBS: [f32; 2] = [0.9, 9.0];

pub struct Paints {
    pub all: Vec<Material>,
    /// The paint of yours, and its cabin and all that's dull.
    pub yours: [Material; 2],
    pub cream: Material,
    pub chrome: Material,
    pub matte: Material,
    pub glass: Handle<GlassMaterial>,
    pub lens: Material,
    pub your_lens: Material,
    /// Glass and bulbs, each dark and braking.
    pub tail: [[Material; 2]; 2],
    pub amber: Material,
}

impl Paints {
    pub fn new(
        materials: &mut Assets<CarMaterial>,
        glasses: &mut Assets<GlassMaterial>,
        sheets: Option<[Handle<Image>; 2]>,
        bends: &Bends,
    ) -> Self {
        let mut add = |base| materials.add(bends.on(base));
        let lens = StandardMaterial {
            base_color: Color::srgb(0.75, 0.75, 0.72),
            perceptual_roughness: 0.1,
            emissive: LENS_GLOW * 0.7,
            ..default()
        };
        let all = PAINTS.map(|(r, g, b)| add(metallic(Color::srgb(r, g, b))));
        // Rubber, seats, seams, the number plate: the colours are in the mesh.
        let matte = add(StandardMaterial {
            perceptual_roughness: 0.8,
            reflectance: 0.25,
            double_sided: true,
            cull_mode: None,
            ..default()
        });
        let yours = sheets.map_or_else(
            || [all[0].clone(), matte.clone()],
            |sheets| {
                // A race car is fresh from its makers, a pickup has seen better days.
                let coat = if which() == Which::Racer { 1.0 } else { 0.6 };
                [coat, 0.0].map(|coat| add(painted(&sheets, coat)))
            },
        );
        Self {
            all: all.to_vec(),
            yours,
            matte,
            cream: add(lacquer(CREAM)),
            chrome: add(StandardMaterial {
                base_color: Color::srgb(0.90, 0.90, 0.91),
                perceptual_roughness: 0.05,
                metallic: 1.0,
                ..default()
            }),
            glass: glasses.add(Cracks::on(
                bends,
                StandardMaterial {
                    base_color: Color::srgba(0.03, 0.04, 0.045, 0.55),
                    perceptual_roughness: 0.06,
                    reflectance: 0.6,
                    alpha_mode: AlphaMode::Blend,
                    // From inside it's clear: see glass.wesl.
                    cull_mode: None,
                    ..default()
                },
            )),
            your_lens: add(lens.clone()),
            lens: add(lens),
            amber: add(StandardMaterial {
                emissive: AMBER_GLOW,
                ..lamp(Color::srgb(0.60, 0.22, 0.02), 0.2, 0.0)
            }),
            tail: [
                GLASS.map(|glow| add(lamp(Color::srgb(0.30, 0.012, 0.010), 0.12, glow))),
                BULBS.map(|glow| add(lamp(Color::srgb(0.45, 0.02, 0.015), 0.3, glow))),
            ],
        }
    }
}

/// As its maker painted it. `coat`: how much of a clear coat is left on it.
fn painted([colour, rest]: &[Handle<Image>; 2], coat: f32) -> StandardMaterial {
    StandardMaterial {
        base_color_texture: Some(colour.clone()),
        metallic_roughness_texture: Some(rest.clone()),
        occlusion_texture: Some(rest.clone()),
        metallic: 1.0,
        perceptual_roughness: 1.0,
        clearcoat: coat,
        clearcoat_perceptual_roughness: if coat == 1.0 { 0.05 } else { 0.12 },
        double_sided: true,
        cull_mode: None,
        ..default()
    }
}

/// Plain colour under a clear, glossy coat.
fn lacquer(base_color: Color) -> StandardMaterial {
    StandardMaterial {
        base_color,
        perceptual_roughness: 0.38,
        clearcoat: 1.0,
        clearcoat_perceptual_roughness: 0.06,
        ..default()
    }
}

/// With metal flakes. Nearly all its light comes back off them, so it's bright where it mirrors the
/// sky and dark elsewhere. With less metal in it, it looks like plastic.
fn metallic(colour: Color) -> StandardMaterial {
    // Light goes through the pigment twice, which makes it deeper.
    let deep = |c: f32| c.powf(1.15) * 1.4;
    let LinearRgba {
        red, green, blue, ..
    } = colour.to_linear();
    StandardMaterial {
        metallic: 0.7,
        perceptual_roughness: 0.30,
        ..lacquer(Color::linear_rgb(deep(red), deep(green), deep(blue)))
    }
}

fn lamp(base_color: Color, perceptual_roughness: f32, glow: f32) -> StandardMaterial {
    StandardMaterial {
        base_color,
        perceptual_roughness,
        emissive: TAIL_GLOW * glow,
        ..default()
    }
}

/// The dark under a car: nothing but its own colour, see-through.
pub fn shade() -> StandardMaterial {
    StandardMaterial {
        unlit: true,
        alpha_mode: AlphaMode::Blend,
        depth_bias: 20.0,
        ..default()
    }
}
