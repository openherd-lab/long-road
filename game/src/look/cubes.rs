//! The sky as cubes, for what shines and for what the sky lights: one as it is, without its sunset, or
//! between two.

use super::photo::sampler;
use bevy::{
    asset::RenderAssetUsages,
    image::Image,
    math::{Quat, Vec2, Vec3},
    render::render_resource::{
        Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension,
    },
    utils::default,
};

/// Six faces of half floats, each with its mips, as `tools/sky.py` writes them.
pub fn cube(raw: &[u8], size: u32, levels: u32) -> Image {
    let mut image = Image::new_uninit(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 6,
        },
        TextureDimension::D2,
        TextureFormat::Rgba16Float,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.mip_level_count = levels;
    image.data = Some(raw.to_vec());
    image.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::Cube),
        ..default()
    });
    image.sampler = sampler(false, 1);
    image
}

/// A number of a cube map's, of sixteen bits.
fn float(h: u16) -> f32 {
    let (power, rest) = ((h >> 10) & 31, (h & 1023) as f32 / 1024.0);
    match power {
        0 => rest * 2.0f32.powi(-14),
        _ => (1.0 + rest) * 2.0f32.powi(power as i32 - 15),
    }
}

fn half(x: f32) -> u16 {
    let power = x.max(1e-4).log2().floor().clamp(-14.0, 15.0);
    let rest = (x.max(1e-4) / power.exp2() - 1.0).clamp(0.0, 0.999);
    ((power as i32 + 15) as u16) << 10 | (rest * 1024.0) as u16
}

/// The same cube as it would be under a grey or a night sky: no sunset in it, only where it's
/// lighter and darker.
pub fn grey(raw: &[u8]) -> Vec<u8> {
    raw.as_chunks::<8>()
        .0
        .iter()
        .flat_map(|texel| {
            let part = |i: usize| float(u16::from_le_bytes([texel[i * 2], texel[i * 2 + 1]]));
            let bright = part(0) * 0.3 + part(1) * 0.6 + part(2) * 0.1;
            let bright = bright / (1.0 + bright);
            [0.82 * bright, 0.95 * bright, 1.20 * bright, 1.0].map(half)
        })
        .flat_map(u16::to_le_bytes)
        .collect()
}

/// Two cubes of the same size in one, with `share` of the second.
pub fn between(one: &[u8], other: &[u8], share: f32) -> Vec<u8> {
    let numbers = |raw: &'_ [u8]| -> Vec<f32> {
        let pairs = raw.as_chunks::<2>().0.iter();
        pairs.map(|two| float(u16::from_le_bytes(*two))).collect()
    };
    (numbers(one).iter().zip(numbers(other)))
        .flat_map(|(a, b)| half(a + (b - a) * share).to_le_bytes())
        .collect()
}

/// Where the middle of a face's texel looks, `u` to the right and `v` down, -1 to 1: `faces` in tools/sky.py.
fn looks(face: usize, u: f32, v: f32) -> Vec3 {
    match face {
        0 => Vec3::new(1.0, -v, u),
        1 => Vec3::new(-1.0, -v, -u),
        2 => Vec3::new(u, 1.0, -v),
        3 => Vec3::new(u, -1.0, v),
        4 => Vec3::new(u, -v, -1.0),
        _ => Vec3::new(-u, -v, 1.0),
    }
}

/// The other way round: which face is seen in that direction, and where on it.
fn seen(d: Vec3) -> (usize, Vec2) {
    let size = d.abs();
    if size.x >= size.y && size.x >= size.z {
        let on = Vec2::new(d.z * d.x.signum(), -d.y) / size.x;
        (usize::from(d.x < 0.0), on)
    } else if size.y >= size.z {
        let on = Vec2::new(d.x, -d.z * d.y.signum()) / size.y;
        (2 + usize::from(d.y < 0.0), on)
    } else {
        let on = Vec2::new(-d.x * d.z.signum(), -d.y) / size.z;
        (4 + usize::from(d.z > 0.0), on)
    }
}

/// The same sky turned by so many radians round Y, as everything else that's turned in the world.
pub fn turned(raw: &[u8], size: usize, levels: u32, by: f32) -> Vec<u8> {
    let numbers: Vec<f32> = (raw.as_chunks::<2>().0.iter())
        .map(|two| float(u16::from_le_bytes(*two)))
        .collect();
    let face_long = numbers.len() / 6;
    let back = Quat::from_rotation_y(-by);
    let mut out = Vec::with_capacity(raw.len());
    for face in 0..6 {
        let mut begins = 0;
        for side in (0..levels).map(|level| size >> level) {
            let middle = |i: usize| (i as f32 + 0.5) / side as f32 * 2.0 - 1.0;
            for (y, x) in (0..side).flat_map(|y| (0..side).map(move |x| (y, x))) {
                let (from, on) = seen(back * looks(face, middle(x), middle(y)));
                let most = (side - 1) as f32;
                let at =
                    ((on + 1.0) * 0.5 * side as f32 - 0.5).clamp(Vec2::ZERO, Vec2::splat(most));
                let (first, part) = (at.floor().as_uvec2(), at.fract());
                let texel = |dx: usize, dy: usize, i: usize| {
                    let (x, y) = (first.x as usize + dx, first.y as usize + dy);
                    let texel = y.min(side - 1) * side + x.min(side - 1);
                    numbers[from * face_long + begins + texel * 4 + i]
                };
                for i in 0..4 {
                    let row = |dy| texel(0, dy, i) + (texel(1, dy, i) - texel(0, dy, i)) * part.x;
                    let value = row(0) + (row(1) - row(0)) * part.y;
                    out.extend(half(value).to_le_bytes());
                }
            }
            begins += side * side * 4;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sky that says where one looks, 0 to 2 in each direction.
    fn plain_sky(size: usize, levels: u32, by: f32) -> Vec<u8> {
        let mut out = Vec::new();
        for face in 0..6 {
            for side in (0..levels).map(|level| size >> level) {
                let middle = |i: usize| (i as f32 + 0.5) / side as f32 * 2.0 - 1.0;
                for (y, x) in (0..side).flat_map(|y| (0..side).map(move |x| (y, x))) {
                    let d = looks(face, middle(x), middle(y)).normalize();
                    let d = Quat::from_rotation_y(-by) * d + 1.0;
                    out.extend(
                        [d.x, d.y, d.z, 1.0]
                            .map(half)
                            .map(u16::to_le_bytes)
                            .concat(),
                    );
                }
            }
        }
        out
    }

    #[test]
    fn a_turned_sky_is_turned_in_every_size() {
        for by in [0.0, 0.5, -3.4] {
            let got = turned(&plain_sky(16, 3, 0.0), 16, 3, by);
            let goal = plain_sky(16, 3, by);
            assert_eq!(got.len(), goal.len());
            for (a, b) in got.as_chunks::<2>().0.iter().zip(goal.as_chunks::<2>().0) {
                let (a, b) = (float(u16::from_le_bytes(*a)), float(u16::from_le_bytes(*b)));
                assert!((a - b).abs() < 0.13, "turned by {by}: {a}, not {b}");
            }
        }
    }

    #[test]
    fn between_two_cubes_is_the_middle() {
        let raw = |x: f32| half(x).to_le_bytes();
        let read = |raw: Vec<u8>| float(u16::from_le_bytes([raw[0], raw[1]]));
        for (share, goal) in [(0.0, 1.0), (0.5, 2.0), (1.0, 3.0)] {
            let got = read(between(&raw(1.0), &raw(3.0), share));
            assert!((got - goal).abs() < 0.01, "{share}: {got}");
        }
    }
}
