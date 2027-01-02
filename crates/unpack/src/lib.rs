//! Unpacks the game's pictures. The game does it by itself; in the browser some helpers do it beside
//! it, each with this crate as a small program of its own: `web/unpack.js`. Not the browser, though it's
//! quick at it: it forgets what colour something see-through has, and leaves would get dark edges.

mod mips;
pub mod squeeze;

pub use mips::with_mips;
use std::{cell::RefCell, io::Cursor};

/// Width, height and RGBA of a WebP.
pub fn unpack(webp: &[u8]) -> (u32, u32, Vec<u8>) {
    let mut decoder = image_webp::WebPDecoder::new(Cursor::new(webp)).expect("a WebP");
    let (w, h) = decoder.dimensions();
    let mut data = vec![0; decoder.output_buffer_size().expect("a size")];
    decoder.read_image(&mut data).expect("a whole picture");
    if !decoder.has_alpha() {
        data = (data.as_chunks::<3>().0.iter())
            .flat_map(|p| [p[0], p[1], p[2], 255])
            .collect();
    }
    (w, h, data)
}

/// For the helpers, plain numbers, so that it needs no glue: what came in, and what came out. Behind
/// the picture are its width, its height and which copies it has, four bytes each.
#[derive(Default)]
struct Desk {
    webp: Vec<u8>,
    picture: Vec<u8>,
}

thread_local!(static DESK: RefCell<Desk> = RefCell::default());

/// Where the page puts a picture's file of so many bytes.
#[unsafe(no_mangle)]
extern "C" fn unpack_room(bytes: usize) -> *mut u8 {
    DESK.with_borrow_mut(|desk| {
        desk.picture = Vec::new();
        desk.webp = vec![0; bytes];
        desk.webp.as_mut_ptr()
    })
}

/// Unpacks it. With `copies` its smaller ones come behind it: 1 for colours, 2 for other numbers,
/// and 4 more to have them all squeezed. Says
/// where the picture is.
#[unsafe(no_mangle)]
extern "C" fn unpack_it(copies: u32) -> *const u8 {
    DESK.with_borrow_mut(|desk| {
        let (w, h, mut picture) = unpack(&std::mem::take(&mut desk.webp));
        if copies > 0 {
            let levels = w.max(h).ilog2() + 1;
            picture = with_mips(w, h, picture, copies & 1 == 1, levels);
            if copies > 4 {
                picture = squeeze::squeeze(w, h, levels, &picture);
            }
        }
        picture.extend([w, h, copies].into_iter().flat_map(u32::to_le_bytes));
        desk.picture = picture;
        desk.picture.as_ptr()
    })
}

/// How many bytes that is.
#[unsafe(no_mangle)]
extern "C" fn unpack_size() -> usize {
    DESK.with_borrow(|desk| desk.picture.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_helper_gives_what_the_game_would_make() {
        // See-through, and its colour stays all the same.
        let pixels = [200, 100, 50, 0, 1, 2, 3, 255];
        let mut webp = Vec::new();
        image_webp::WebPEncoder::new(&mut webp)
            .encode(&pixels, 2, 1, image_webp::ColorType::Rgba8)
            .expect("a WebP");
        assert_eq!(unpack(&webp), (2, 1, pixels.to_vec()));

        unpack_room(webp.len());
        DESK.with_borrow_mut(|desk| desk.webp.copy_from_slice(&webp));
        unpack_it(0);
        assert_eq!(unpack_size(), pixels.len() + 12);
        let picture = DESK.with_borrow(|desk| desk.picture.clone());
        assert_eq!(picture[..8], pixels);
        assert_eq!(picture[8..], [2, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0]);

        unpack_room(webp.len());
        DESK.with_borrow_mut(|desk| desk.webp.copy_from_slice(&webp));
        unpack_it(1);
        let copies = with_mips(2, 1, pixels.to_vec(), true, 2);
        let picture = DESK.with_borrow(|desk| desk.picture.clone());
        assert_eq!(picture[..12], copies);
        assert_eq!(picture[20..], [1, 0, 0, 0]);
    }
}
