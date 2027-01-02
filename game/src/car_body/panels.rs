//! The parts of your car that open: two doors, the bonnet and the boot lid.
//!
//! Your car is one mesh for each material while they're all shut, as it costs less to draw. See
//! `Leaf` in ../dents/panels.rs for how they open and come off.

use super::{
    doors, howl, ironvale, lids,
    model::{Which, which},
    shape::Shape,
};
use bevy::prelude::*;
use coach::Hinge;

/// How many there are, and which is which.
pub const PANELS: usize = 4;
pub const DOORS: [usize; 2] = [0, 1];
pub const BONNET: usize = 2;
pub const BOOT: usize = 3;

/// Everything that moves with one of them, where it is while it's shut.
#[derive(Default, Clone)]
pub struct Panel {
    pub paint: Shape,
    pub matte: Shape,
    pub chrome: Shape,
    pub glass: Shape,
    /// What can't be seen while it's shut.
    pub under: Shape,
}

impl Panel {
    pub fn mirrored(&self) -> Panel {
        let [paint, matte, chrome, glass, under] = [
            &self.paint,
            &self.matte,
            &self.chrome,
            &self.glass,
            &self.under,
        ]
        .map(Shape::mirrored);
        Panel {
            paint,
            matte,
            chrome,
            glass,
            under,
        }
    }
}

/// How it's held.
pub fn hinge(panel: usize) -> Hinge {
    if which() == Which::Howl {
        return howl::hinge(panel);
    }
    let artist = which() == Which::Ironvale;
    match panel {
        0 if artist => ironvale::door(-1.0),
        1 if artist => ironvale::door(1.0),
        BONNET if artist => ironvale::bonnet(),
        BOOT if artist => ironvale::boot(),
        0 => doors::hinge(-1.0),
        1 => doors::hinge(1.0),
        BONNET => lids::bonnet_hinge(),
        _ => lids::boot_hinge(),
    }
}

/// Where a loose one touches the road, round the middle of its weight.
pub fn corners(panel: usize) -> [Vec3; 5] {
    let flat = match panel {
        0 | 1 => {
            return [
                (-0.45, -0.3),
                (-0.45, 0.25),
                (0.45, -0.3),
                (0.45, 0.25),
                (0.1, 0.55),
            ]
            .map(|(z, y)| Vec3::new(0.0, y, z));
        }
        BONNET if which() == Which::Ironvale => ironvale::BONNET,
        BONNET if which() == Which::Howl => howl::BONNET,
        BOOT if which() == Which::Ironvale => ironvale::BOOT,
        BONNET => lids::BONNET,
        _ => lids::BOOT,
    };
    let half = Vec3::new(flat.half, 0.0, (flat.z[1] - flat.z[0]) / 2.0);
    let corner = |x: f32, z: f32| half * Vec3::new(x, 0.0, z);
    [
        corner(-1.0, -1.0),
        corner(1.0, -1.0),
        corner(-1.0, 1.0),
        corner(1.0, 1.0),
        Vec3::Y * 0.05,
    ]
}
