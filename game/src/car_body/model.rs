//! A car made by an artist, as `tools/car.py` makes it for `assets/car/`: one mesh for each of our
//! materials, in the car's own frame. So it bends, gets dirty and lights up like one made in code.
//!
//! `LONG_DETOUR_CAR=ironvale`, or `?car=ironvale` in the browser, says which one: see [`Which`].

use super::{
    coupe::Shapes,
    packed::Packed,
    panels::{PANELS, Panel},
    shape::Shape,
};
use crate::beside::asset;
use bevy::prelude::*;
use std::sync::OnceLock;

/// Where its wheels are, when the car's physics has them at `Wheel::centre`.
#[derive(Clone, Copy, Default)]
pub struct Stance {
    /// So many times as far from the middle.
    pub wide: f32,
    /// Its wheels are larger: their middle is this much higher, metres.
    pub lift: f32,
}

impl Stance {
    pub const OURS: Self = Self {
        wide: 1.0,
        lift: 0.0,
    };
    const CONCEPT: Self = Self {
        wide: 1.19,
        lift: 0.03,
    };
    const IRONVALE: Self = Self {
        wide: 0.965,
        lift: -0.007,
    };

    const HOWL: Self = Self {
        wide: 0.872,
        lift: -0.005,
    };

    const RACER: Self = Self {
        wide: 1.045,
        lift: 0.02,
    };

    pub fn place(self, centre: Vec3) -> Vec3 {
        centre * Vec3::new(self.wide, 1.0, 1.0) + Vec3::Y * self.lift
    }
}

#[derive(Default)]
pub struct Model {
    pub shapes: Shapes,
    /// Tyre and rim, looking to the right.
    pub wheel: (Shape, Shape),
    /// The rear one, where that's another.
    pub rear: Option<(Shape, Shape)>,
    pub stance: Stance,
}

/// The cars you can have. In the browser they're known by their place here: `web/quality.js`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Which {
    /// The coupe made in code.
    Ours,
    Concept,
    Ironvale,
    /// The Iron Howl, a pickup.
    Howl,
    /// The one for the race track.
    Racer,
}

pub fn which() -> Which {
    static WHICH: OnceLock<Which> = OnceLock::new();
    *WHICH.get_or_init(asked)
}

fn asked() -> Which {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::prelude::*;
        #[wasm_bindgen]
        extern "C" {
            #[wasm_bindgen(js_name = longDetourCar)]
            fn car() -> u32;
        }
        match car() {
            0 => Which::Ours,
            1 => Which::Concept,
            2 => Which::Ironvale,
            4 => Which::Racer,
            _ => Which::Howl,
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        match std::env::var("LONG_DETOUR_CAR").as_deref() {
            Ok("ours") => Which::Ours,
            Ok("concept") => Which::Concept,
            Ok("ironvale") => Which::Ironvale,
            Ok("racer") => Which::Racer,
            _ => Which::Howl,
        }
    }
}

/// Whether your car is an artist's.
pub fn chosen() -> bool {
    which() != Which::Ours
}

/// Whether it's the one for the race track.
pub fn racer() -> bool {
    which() == Which::Racer
}

/// How it drives.
pub fn make() -> &'static car::Make {
    match which() {
        Which::Howl => &car::PICKUP,
        Which::Racer => &car::RACER,
        _ => &car::COUPE,
    }
}

/// Where the right exhaust ends, and which way it points. The left one is its mirror image.
pub fn pipes() -> (Vec3, Vec3) {
    let back = Vec3::new(0.0, 0.02, 1.0);
    match which() {
        Which::Ours => (Vec3::new(0.48, 0.285, 1.82), back),
        Which::Concept => (Vec3::new(0.36, 0.275, 1.98), back),
        Which::Ironvale => (Vec3::new(0.525, 0.17, 2.06), back),
        // At its sides, behind the doors.
        Which::Howl => (Vec3::new(0.71, 0.18, 0.56), Vec3::new(0.55, 0.05, 0.83)),
        // Two beside each other, in the middle under the wing.
        Which::Racer => (Vec3::new(0.13, 0.59, 2.17), back),
    }
}

/// Whether nobody can sit in it yet.
pub fn empty() -> bool {
    which() == Which::Concept
}

/// `None` for the one that's made in code.
pub fn model() -> Option<Model> {
    match which() {
        Which::Ours => None,
        Which::Concept => Some(unpack(asset!("car/concept.bin"), Stance::CONCEPT)),
        Which::Ironvale => Some(unpack(asset!("car/ironvale.bin"), Stance::IRONVALE)),
        Which::Howl => Some(painted(asset!("car/howl.bin"), Stance::HOWL)),
        Which::Racer => Some(painted(asset!("car/racer.bin"), Stance::RACER)),
    }
}

/// The pictures of a car that its maker painted: colour; how open, rough and metallic it is.
pub fn sheets() -> Option<[&'static [u8]; 2]> {
    match which() {
        Which::Howl => Some([asset!("car/howl.webp"), asset!("car/howl_orm.webp")]),
        Which::Racer => Some([asset!("car/racer.webp"), asset!("car/racer_orm.webp")]),
        _ => None,
    }
}

/// As `tools/painted.py` makes it.
fn painted(file: &'static [u8], stance: Stance) -> Model {
    let mut packed = Packed(file);
    let all: [Shape; 11] = std::array::from_fn(|_| packed.shape());
    let panels: [Panel; PANELS] = std::array::from_fn(|_| packed.panel());
    let bays = [packed.shape(), packed.shape()];
    let [
        paint,
        chrome,
        matte,
        glass,
        lens,
        bulbs,
        amber,
        tyre,
        rim,
        rear,
        wheel,
    ] = all;
    Model {
        shapes: Shapes {
            paint,
            chrome,
            matte,
            glass,
            lens,
            bulbs,
            amber,
            wheel,
            panels,
            bays,
            ..default()
        },
        wheel: (tyre, rim),
        rear: Some((rear, Shape::default())),
        stance,
    }
}

fn unpack(file: &'static [u8], stance: Stance) -> Model {
    let mut packed = Packed(file);
    // The order is that of the meshes in tools/car.py and tools/ironvale.py.
    let [paint, chrome, matte, glass, lens, bulbs, amber, tyre, rim] =
        std::array::from_fn(|_| packed.shape());
    // Only where it opens.
    let (panels, bays, wheel) = if packed.0.is_empty() {
        default()
    } else {
        let panels: [Panel; PANELS] = std::array::from_fn(|_| packed.panel());
        let bays = [packed.shape(), packed.shape()];
        (panels, bays, packed.shape())
    };
    Model {
        shapes: Shapes {
            paint,
            chrome,
            matte,
            glass,
            lens,
            bulbs,
            amber,
            panels,
            bays,
            wheel,
            ..default()
        },
        wheel: (tyre, rim),
        rear: None,
        stance,
    }
}
