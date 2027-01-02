//! Photographs from `assets/`, unpacked, with the smaller copies (mips) that keep them calm far away.

pub mod later;
mod opened;

pub use opened::unpack;
use opened::{Kind, Opened, small, unpack_small};

use bevy::{
    asset::RenderAssetUsages,
    image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{
        Extent3d, TextureDimension, TextureFormat, TextureViewDescriptor, TextureViewDimension,
    },
};

pub(super) fn sampler(repeat: bool, sharp: u16) -> ImageSampler {
    let mode = if repeat {
        ImageAddressMode::Repeat
    } else {
        ImageAddressMode::ClampToEdge
    };
    ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: mode,
        address_mode_v: mode,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: sharp,
        ..default()
    })
}

/// How sharp a picture stays that's seen at a slant. Without a graphics card, as screenshots are drawn,
/// that would take minutes, or for ever where a surface has no clear slant.
fn slanted() -> u16 {
    let without_card = std::env::args().any(|arg| arg == "--screenshot");
    if without_card { 1 } else { 8 }
}

/// For twigs: a fir's boughs lie nearly flat and are seen edge on. Without this the card takes a copy so
/// small that the needles run together, and the twigs look like an oak's leaves.
pub fn edge_on(image: &mut Image) {
    image.sampler = sampler(false, slanted());
}

/// How bright the blotch at a whole number is, 0 to 1. They repeat after 64.
pub fn blotch(x: i32, y: i32) -> f32 {
    let (x, y) = (x.rem_euclid(64) as u32, y.rem_euclid(64) as u32);
    let mut h = x.wrapping_mul(0x9E37_79B1) ^ y.wrapping_mul(0x85EB_CA77);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B_3C6D);
    h = (h ^ (h >> 12)).wrapping_mul(0x297A_2D39);
    ((h ^ (h >> 15)) >> 8) as f32 / 16_777_216.0
}

/// A square of soft blotches, 64 to a side, that repeats without a seam.
fn soft_noise(size: u32) -> Vec<u8> {
    let cell = |x: u32, y: u32| blotch(x as i32, y as i32);
    let step = size / 64;
    let mut data = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let ease = |t: f32| t * t * (3.0 - 2.0 * t);
            let (u, v) = (
                ease((x % step) as f32 / step as f32),
                ease((y % step) as f32 / step as f32),
            );
            let (i, j) = (x / step, y / step);
            let near = cell(i, j) * (1.0 - u) + cell(i + 1, j) * u;
            let far = cell(i, j + 1) * (1.0 - u) + cell(i + 1, j + 1) * u;
            let value = ((near * (1.0 - v) + far * v) * 255.0) as u8;
            // Alpha is never stored as a square root, so that's where the noise is.
            data.extend([value, value, value, value]);
        }
    }
    data
}

/// All sizes down to one texel.
fn every(w: u32, h: u32) -> u32 {
    w.max(h).ilog2() + 1
}

/// Several pictures of one size, behind each other in one texture. With `noise`, the last layer is
/// soft noise for the shaders to look up.
pub fn layers(webps: &[&[u8]], srgb: bool, noise: bool) -> Image {
    piled(webps, Kind::solid(srgb), noise)
}

fn piled(webps: &[&[u8]], kind: Kind, noise: bool) -> Image {
    if let Some(room) = promised(webps, kind, every, noise) {
        return stacked(room);
    }
    let mut data = Vec::new();
    let (mut w, mut h, mut levels) = (0, 0, 0);
    for webp in webps {
        let pixels;
        (w, h, pixels) = unpack_small(webp, kind, every);
        levels = every(w, h);
        if data.is_empty() {
            data = pixels;
            data.reserve_exact(data.len() * (webps.len() - 1 + usize::from(noise)));
        } else {
            data.extend(pixels);
        }
    }
    if noise {
        data.extend(small(Opened::plain(w, h, soft_noise(w)), kind, levels));
    }
    let count = webps.len() as u32 + u32::from(noise);
    stacked(image(w, h, count, data, kind, levels))
}

/// Only a colour each, behind each other, where `layers` belong that aren't there yet.
pub fn blank(colours: &[[u8; 4]], srgb: bool) -> Image {
    stacked(image(
        1,
        1,
        colours.len() as u32,
        colours.concat(),
        Kind::whole(srgb),
        1,
    ))
}

/// Room for `layers` that come one by one: see `later`.
fn empty(size: u32, many: u32, kind: Kind) -> Image {
    let mut image = image(size, size, many, Vec::new(), kind, size.ilog2() + 1);
    image.data = None;
    stacked(image)
}

/// Room for pictures, all of one size, that the page puts on the graphics card itself once its helpers have
/// unpacked them: `web/late.js`, which knows by the label what belongs here. None if it can't: always so
/// outside the browser. With `noise` the last layer is that.
fn promised(
    webps: &[&[u8]],
    kind: Kind,
    levels: impl Fn(u32, u32) -> u32,
    noise: bool,
) -> Option<Image> {
    let names = opened::names(webps)?;
    let (w, h) = opened::coming(&names, kind)?;
    let (many, levels) = (names.len() as u32 + u32::from(noise), levels(w, h));
    let mut image = image(w, h, many, Vec::new(), kind, levels);
    image.data = None;
    let label = format!("late:{}:{}", kind.number(), names.join("|"));
    if noise {
        opened::extra(
            &label,
            &small(Opened::plain(w, h, soft_noise(w)), kind, levels),
        );
    }
    // There are some dozens in a game, and each is made once.
    image.texture_descriptor.label = Some(label.leak());
    Some(image)
}

fn stacked(mut image: Image) -> Image {
    image.sampler = sampler(true, slanted());
    image.texture_view_descriptor = Some(TextureViewDescriptor {
        dimension: Some(TextureViewDimension::D2Array),
        ..default()
    });
    image
}

/// One picture that repeats. Its small copies keep as much leaf above the `cut` as it has itself.
pub fn leafy(webp: &[u8], cut: f32) -> Image {
    let kind = if cut > 0.0 {
        Kind::whole(true)
    } else {
        Kind::solid(true)
    };
    let mut image = piled(&[webp], kind, false);
    let (w, h) = (image.width(), image.height());
    let levels = image.texture_descriptor.mip_level_count;
    if cut > 0.0
        && let Some(data) = &mut image.data
    {
        Tiles::leaves(1, 1, cut).keep_leaves(w, h, levels, data);
    }
    image
}

/// How an atlas is divided, and from which alpha on its leaves are drawn, 0 if it has none.
#[derive(Clone, Copy)]
pub struct Tiles {
    across: usize,
    down: usize,
    cut: f32,
}

impl Tiles {
    pub fn plain(across: usize, down: usize) -> Self {
        let cut = 0.0;
        Self { across, down, cut }
    }

    /// Small copies cover as much of each tile as the large one: thin leaves would be lost.
    pub fn leaves(across: usize, down: usize, cut: f32) -> Self {
        Self { across, down, cut }
    }

    /// They stop shrinking before tiles run together.
    fn levels(self, w: u32, h: u32) -> u32 {
        (w / self.across as u32).min(h / self.down as u32).ilog2() + 1 - 3
    }

    /// Makes up in each smaller copy for what fell below the cut (Castaño, "Computing alpha mipmaps").
    fn keep_leaves(self, w: u32, h: u32, levels: u32, data: &mut [u8]) {
        let (mut w, mut h, mut start) = (w as usize, h as usize, 0);
        let mut wanted = vec![0.0; self.across * self.down];
        for level in 0..levels {
            let (tw, th) = (w / self.across, h / self.down);
            for (tile, wanted) in wanted.iter_mut().enumerate() {
                let corner = (tile / self.across * th) * w + tile % self.across * tw;
                let texels = || {
                    (0..th).flat_map(move |y| {
                        (0..tw).map(move |x| start + (corner + y * w + x) * 4 + 3)
                    })
                };
                let mut counts = [0usize; 256];
                texels().for_each(|i| counts[data[i] as usize] += 1);
                if level == 0 {
                    *wanted = covered(&counts, self.cut * 255.0) / (tw * th) as f32;
                    continue;
                }
                let more = stretch(&counts, self.cut * 255.0, *wanted * (tw * th) as f32);
                texels().for_each(|i| data[i] = (data[i] as f32 * more).min(255.0) as u8);
            }
            start += w * h * 4;
            (w, h) = ((w / 2).max(1), (h / 2).max(1));
        }
    }
}

/// How many texels are above `cut`, with those near it in part, as they're drawn.
fn covered(counts: &[usize; 256], cut: f32) -> f32 {
    let part = |alpha: usize| ((alpha as f32 - cut) / 90.0 + 0.5).clamp(0.0, 1.0);
    counts
        .iter()
        .enumerate()
        .map(|(a, &n)| part(a) * n as f32)
        .sum()
}

/// What to multiply alpha by so that `wanted` texels are above `cut`.
fn stretch(counts: &[usize; 256], cut: f32, wanted: f32) -> f32 {
    let (mut low, mut high) = (0.7, 3.0);
    for _ in 0..12 {
        let middle = (low + high) * 0.5;
        if covered(counts, cut / middle) < wanted {
            low = middle;
        } else {
            high = middle;
        }
    }
    (low + high) * 0.5
}

/// Several pictures side by side.
pub fn atlas(webp: &[u8], tiles: Tiles) -> (Image, Vec2) {
    spread(webp, tiles, Kind::whole(true))
}

/// The same for whole plants from afar, squeezed. Their leaves are too small there for what a block loses.
pub fn afar(webp: &[u8], tiles: Tiles) -> (Image, Vec2) {
    spread(webp, tiles, Kind::solid(true))
}

fn spread(webp: &[u8], tiles: Tiles, kind: Kind) -> (Image, Vec2) {
    let levels = |w, h| tiles.levels(w, h);
    let mut image = promised(&[webp], kind, levels, false).unwrap_or_else(|| {
        let (w, h, data) = unpack_small(webp, kind, levels);
        image(w, h, 1, data, kind, levels(w, h))
    });
    image.sampler = sampler(false, 1);
    let pixels = Vec2::new(image.width() as f32, image.height() as f32);
    (image, pixels)
}

/// Only where there's something in an atlas, for the shadows: its alpha, from the second largest copy.
/// Four times less to read than with the colours.
pub fn outline(atlas: &Image) -> Image {
    let (w, h) = (atlas.width(), atlas.height());
    let (half_w, half_h) = (w / 2, h / 2);
    let (from, many) = (4 * w * h, half_w * half_h);
    let alpha = atlas.data.iter().flatten().skip(from as usize + 3);
    let data = alpha.step_by(4).take(many as usize).copied().collect();
    let mut outline = image(half_w, half_h, 1, data, Kind::whole(false), 1);
    outline.texture_descriptor.format = TextureFormat::R8Unorm;
    outline.sampler = sampler(false, 1);
    outline
}

/// One picture that repeats, on its own: `layers` makes stacks.
pub fn repeating(webp: &[u8]) -> Image {
    let kind = Kind::solid(true);
    let mut image = promised(&[webp], kind, every, false).unwrap_or_else(|| {
        let (w, h, data) = unpack_small(webp, kind, every);
        image(w, h, 1, data, kind, every(w, h))
    });
    image.sampler = sampler(true, 2);
    image
}

/// The same for what isn't colour.
pub fn numbers(webp: &[u8], tiles: Tiles) -> Image {
    let (kind, levels) = (Kind::whole(false), |w, h| tiles.levels(w, h));
    let mut image = promised(&[webp], kind, levels, false).unwrap_or_else(|| {
        let (w, h, data) = unpack_small(webp, kind, levels);
        image(w, h, 1, data, kind, levels(w, h))
    });
    image.sampler = sampler(false, 1);
    image
}

/// The picture wrapped around a model. Its parts lie close together on it, so the smallest copies,
/// where they'd run into each other, are left out.
pub fn sheet(webp: &[u8], srgb: bool) -> Image {
    let levels = |w: u32, h: u32| w.min(h).ilog2() - 4;
    let kind = Kind::solid(srgb);
    let mut image = promised(&[webp], kind, levels, false).unwrap_or_else(|| {
        let (w, h, data) = unpack_small(webp, kind, levels);
        image(w, h, 1, data, kind, levels(w, h))
    });
    image.sampler = sampler(false, slanted());
    image
}

/// One picture as it is.
pub fn plain(webp: &[u8]) -> Image {
    let (w, h, data) = unpack(webp);
    let mut image = image(w, h, 1, data, Kind::whole(true), 1);
    image.sampler = sampler(false, 1);
    image
}

/// One picture whose numbers aren't colours: they come as they are, not as light.
pub fn untinted(webp: &[u8]) -> Image {
    let (w, h, data) = unpack(webp);
    let mut image = image(w, h, 1, data, Kind::whole(false), 1);
    image.sampler = sampler(false, 1);
    image
}

fn image(w: u32, h: u32, layers: u32, data: Vec<u8>, kind: Kind, levels: u32) -> Image {
    let mut image = Image::new_uninit(
        Extent3d {
            width: w,
            height: h,
            depth_or_array_layers: layers,
        },
        TextureDimension::D2,
        match (kind.srgb, kind.squeezed) {
            (true, true) => TextureFormat::Bc7RgbaUnormSrgb,
            (false, true) => TextureFormat::Bc7RgbaUnorm,
            (true, false) => TextureFormat::Rgba8UnormSrgb,
            (false, false) => TextureFormat::Rgba8Unorm,
        },
        RenderAssetUsages::RENDER_WORLD,
    );
    image.texture_descriptor.mip_level_count = levels;
    image.data = Some(data);
    image
}
