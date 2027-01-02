//! Pictures that only some place needs, such as the race track's: on the road they're unpacked beside the
//! game once they're asked for, and go to the graphics card one in a frame, so that none is late for it.

use super::{
    empty,
    opened::{self, Kind, Opened, small},
};
use bevy::{
    prelude::*,
    render::{
        Render, RenderApp, RenderSystems,
        render_asset::RenderAssets,
        render_resource::{
            Extent3d, Origin3d, TexelCopyBufferLayout, TexelCopyTextureInfo, TextureAspect,
        },
        renderer::RenderQueue,
        texture::GpuImage,
    },
};
use std::sync::{
    Arc, Mutex, PoisonError,
    atomic::{AtomicUsize, Ordering},
};

/// One in `game/assets/`. In the browser it's asked for by its name, everywhere else it's in the program.
#[derive(Clone, Copy)]
pub struct Picture {
    pub name: &'static str,
    pub file: fn() -> &'static [u8],
}

impl Picture {
    /// Asks for it, the first time, with its small copies. True once `take` needn't wait (`web/later.js`).
    fn ready(self, kind: Kind) -> bool {
        #[cfg(target_arch = "wasm32")]
        {
            use wasm_bindgen::prelude::*;
            #[wasm_bindgen]
            extern "C" {
                #[wasm_bindgen(js_name = longDetourReady)]
                fn ready(name: &str, kind: u32) -> bool;
            }
            ready(self.name, kind.number())
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = kind;
            true
        }
    }

    fn take(self) -> Opened {
        #[cfg(target_arch = "wasm32")]
        return opened::given(self.name);
        #[cfg(not(target_arch = "wasm32"))]
        opened::open((self.file)(), false)
    }
}

/// Pictures of one size behind each other, as `layers` makes them, that come one by one.
#[derive(Component)]
pub struct Stack {
    pub image: Handle<Image>,
    pictures: Vec<Picture>,
    size: u32,
    kind: Kind,
    /// Somebody is there already: all that's missing comes at once, though that frame takes longer.
    pub hurries: bool,
    sent: usize,
    placed: Arc<AtomicUsize>,
}

impl Stack {
    /// For square pictures, `size` wide. The room for them is taken at once.
    pub fn new(images: &mut Assets<Image>, pictures: Vec<Picture>, size: u32, srgb: bool) -> Self {
        let kind = Kind::solid(srgb);
        let image = images.add(empty(size, pictures.len() as u32, kind));
        Self {
            image,
            pictures,
            size,
            kind,
            hurries: false,
            sent: 0,
            placed: Arc::default(),
        }
    }

    /// Every picture is on the graphics card, so it can be shown.
    pub fn whole(&self) -> bool {
        self.placed.load(Ordering::Relaxed) == self.pictures.len()
    }

    /// The next one with its small copies, once it's unpacked. In a hurry the game unpacks it itself.
    fn next(&mut self) -> Option<Layer> {
        let hurries = self.hurries;
        let next = self.pictures.get(self.sent);
        let picture = next.filter(|next| hurries || next.ready(self.kind))?;
        // A helper has made the small copies too, unless the game had to unpack it itself.
        let opened = picture.take();
        let size = (opened.w, opened.h);
        assert_eq!(size, (self.size, self.size), "{}", picture.name);
        let data = small(opened, self.kind, self.size.ilog2() + 1);
        let layer = Layer {
            image: self.image.id(),
            at: self.sent as u32,
            size: self.size,
            squeezed: self.kind.squeezed,
            data,
            placed: self.placed.clone(),
        };
        self.sent += 1;
        Some(layer)
    }
}

/// One picture on its way to the card.
struct Layer {
    image: AssetId<Image>,
    at: u32,
    size: u32,
    squeezed: bool,
    data: Vec<u8>,
    placed: Arc<AtomicUsize>,
}

/// From the game to where it's drawn.
#[derive(Resource, Clone, Default)]
struct Post(Arc<Mutex<Vec<Layer>>>);

pub struct LaterPlugin;

impl Plugin for LaterPlugin {
    fn build(&self, app: &mut App) {
        let post = Post::default();
        app.insert_resource(post.clone()).add_systems(Update, send);
        if let Some(render) = app.get_sub_app_mut(RenderApp) {
            render
                .insert_resource(post)
                .add_systems(Render, place.in_set(RenderSystems::PrepareResources));
        }
    }
}

/// From one picture to the next, in seconds. Right behind each other the first ones had to wait for the
/// card, each for a tenth of a second.
const APART: f32 = 0.15;

/// One at a time, and none before the last has been placed, if nobody hurries.
fn send(
    mut stacks: Query<&mut Stack>,
    (post, time): (Res<Post>, Res<Time<Real>>),
    mut rests: Local<f32>,
) {
    *rests -= time.delta_secs();
    let mut post = post.0.lock().unwrap_or_else(PoisonError::into_inner);
    for mut stack in stacks.iter_mut().filter(|stack| stack.hurries) {
        post.extend(std::iter::from_fn(|| stack.next()));
    }
    if *rests <= 0.0
        && post.is_empty()
        && let Some(layer) = stacks.iter_mut().find_map(|mut stack| stack.next())
    {
        post.push(layer);
        *rests = APART;
    }
}

/// Where each copy of a picture begins in its data, how wide it is, and how many bytes a row has: squeezed,
/// that's a row of blocks.
fn copies(size: u32, squeezed: bool) -> impl Iterator<Item = (usize, u32, u32)> {
    (0..=size.ilog2()).scan(0, move |start, level| {
        let (from, wide) = (*start, size >> level);
        let (wide, rows, row) = if squeezed {
            let blocks = wide.div_ceil(4);
            (blocks * 4, blocks, blocks * 16)
        } else {
            (wide, wide, wide * 4)
        };
        *start += (row * rows) as usize;
        Some((from, wide, row))
    })
}

fn place(post: Res<Post>, images: Res<RenderAssets<GpuImage>>, queue: Res<RenderQueue>) {
    let mut post = post.0.lock().unwrap_or_else(PoisonError::into_inner);
    // One whose texture isn't there yet stays in the post.
    post.retain(|layer| {
        let image = images.get(layer.image);
        image.inspect(|image| write(layer, image, &queue)).is_none()
    });
}

fn write(layer: &Layer, image: &GpuImage, queue: &RenderQueue) {
    let sizes = copies(layer.size, layer.squeezed);
    for (level, (from, wide, row)) in sizes.enumerate() {
        queue.write_texture(
            TexelCopyTextureInfo {
                texture: &image.texture,
                mip_level: level as u32,
                origin: Origin3d {
                    x: 0,
                    y: 0,
                    z: layer.at,
                },
                aspect: TextureAspect::All,
            },
            &layer.data[from..],
            TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row),
                rows_per_image: None,
            },
            Extent3d {
                width: wide,
                height: wide,
                depth_or_array_layers: 1,
            },
        );
    }
    layer.placed.fetch_add(1, Ordering::Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::beside::asset;

    #[test]
    fn the_copies_fill_what_with_mips_makes() {
        let size = 64;
        let data = unpack::with_mips(size, size, vec![9; 64 * 64 * 4], true, 7);
        let (from, wide, row) = copies(size, false).last().unwrap();
        assert_eq!((from + 4, wide, row), (data.len(), 1, 4));
        let blocks = unpack::squeeze::squeeze(size, size, 7, &data);
        let (from, wide, row) = copies(size, true).last().unwrap();
        assert_eq!((from + 16, wide, row), (blocks.len(), 4, 16));
    }

    #[test]
    fn pictures_come_one_by_one_and_in_order() {
        let net = Picture {
            name: "track/smooth_n.webp",
            file: || asset!("track/smooth_n.webp"),
        };
        let mut stack = Stack::new(&mut Assets::default(), vec![net, net], 512, false);
        for at in 0..2 {
            assert_eq!(stack.next().unwrap().at, at);
        }
        assert!(stack.next().is_none());
        // Sent isn't placed.
        assert!(!stack.whole());
    }

    #[test]
    fn in_a_hurry_all_come_at_once() {
        let smooth = Picture {
            name: "track/smooth_n.webp",
            file: || asset!("track/smooth_n.webp"),
        };
        let sent = |hurries| {
            let mut app = App::new();
            let mut stack = Stack::new(&mut Assets::default(), vec![smooth; 3], 512, false);
            stack.hurries = hurries;
            app.init_resource::<Post>()
                .init_resource::<Time<Real>>()
                .add_systems(Update, send);
            app.world_mut().spawn(stack);
            app.update();
            app.world().resource::<Post>().0.lock().unwrap().len()
        };
        assert_eq!((sent(false), sent(true)), (1, 3));
    }
}
