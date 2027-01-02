//! How a picture comes: from its file, or from a helper beside the game that has done more with it already.

use unpack::{
    squeeze::{size_of, squeeze},
    with_mips,
};

/// What becomes of a picture on its way to the graphics card.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Kind {
    /// Colours, and not other numbers.
    pub srgb: bool,
    /// In blocks, a quarter of the size: see `crates/unpack/src/squeeze.rs`.
    pub squeezed: bool,
}

impl Kind {
    /// As it is. Leaves need it: at their edges a block holds too much that differs.
    pub fn whole(srgb: bool) -> Self {
        let squeezed = false;
        Self { srgb, squeezed }
    }

    /// Of something solid. Its colours are squeezed where the card can read that, but not its bumps: in
    /// those you'd see it.
    pub fn solid(srgb: bool) -> Self {
        let squeezed = srgb && squeezes();
        Self { srgb, squeezed }
    }

    /// The same as `unpack_it` in `crates/unpack` and `copies` in `web/unpack.js` say it.
    pub fn number(self) -> u32 {
        (if self.srgb { 1 } else { 2 }) + if self.squeezed { 4 } else { 0 }
    }
}

/// Whether the graphics card reads squeezed pictures. All do in a computer with Windows, and most Macs.
/// The page knows before the game: its helpers begin long before the game has the card.
fn squeezes() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::prelude::*;
        #[wasm_bindgen]
        extern "C" {
            #[wasm_bindgen(js_name = longDetourSqueezes)]
            fn squeezes() -> bool;
        }
        squeezes()
    }
    #[cfg(not(target_arch = "wasm32"))]
    false
}

/// A picture, and what a helper has made of it already: `Kind::number`, or 0 for nothing.
pub(super) struct Opened {
    pub w: u32,
    pub h: u32,
    data: Vec<u8>,
    made: u32,
}

impl Opened {
    pub fn plain(w: u32, h: u32, data: Vec<u8>) -> Self {
        let made = 0;
        Self { w, h, data, made }
    }

    fn file(webp: &[u8]) -> Self {
        let (w, h, data) = unpack::unpack(webp);
        Self::plain(w, h, data)
    }
}

/// In the browser most are unpacked already, beside the game: then `webp` is only the picture's name, and
/// it's given once (`web/beside.js`). Whoever asks again gets the file, and so does who can't use what
/// the helper made.
pub(super) fn open(webp: &[u8], squeezed: bool) -> Opened {
    #[cfg(target_arch = "wasm32")]
    if let Some(name) = webp.strip_prefix(b"picture:") {
        let name = std::str::from_utf8(name).expect("a name");
        let opened = given(name);
        return if opened.made > 4 && !squeezed {
            given(name)
        } else {
            opened
        };
    }
    let _ = squeezed;
    Opened::file(webp)
}

/// What they're called, if all of them are only names: see `open`.
pub(super) fn names<'a>(webps: &[&'a [u8]]) -> Option<Vec<&'a str>> {
    let name = |webp: &&'a [u8]| std::str::from_utf8(webp.strip_prefix(b"picture:")?).ok();
    webps.iter().map(name).collect()
}

/// How large these pictures are, if the page brings them all to the graphics card by itself, as `kind`.
#[cfg(target_arch = "wasm32")]
pub(super) fn coming(names: &[&str], kind: Kind) -> Option<(u32, u32)> {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = longDetourSize)]
        fn size(name: &str, kind: u32) -> Vec<u32>;
    }
    let mut sizes = names.iter().map(|name| size(name, kind.number()));
    let first = sizes.next()?;
    let (&[w, h], true) = (&first[..], sizes.all(|size| size == first)) else {
        return None;
    };
    Some((w, h))
}

/// A last layer of the game's own, for the texture with this label.
#[cfg(target_arch = "wasm32")]
pub(super) fn extra(label: &str, data: &[u8]) {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = longDetourExtra)]
        fn extra(label: &str, data: Vec<u8>);
    }
    extra(label, data.to_vec());
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn coming(_: &[&str], _: Kind) -> Option<(u32, u32)> {
    None
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn extra(_: &str, _: &[u8]) {}

/// Width, height and RGBA.
pub fn unpack(webp: &[u8]) -> (u32, u32, Vec<u8>) {
    let Opened { w, h, mut data, .. } = open(webp, false);
    data.truncate((w * h * 4) as usize);
    (w, h, data)
}

/// The same with so many sizes of it behind each other, the largest first. A helper has made the smaller
/// ones, where `copies` in `web/unpack.js` knew what's in the picture.
pub(super) fn unpack_small(
    webp: &[u8],
    kind: Kind,
    levels: impl Fn(u32, u32) -> u32,
) -> (u32, u32, Vec<u8>) {
    let opened = open(webp, kind.squeezed);
    let (w, h) = (opened.w, opened.h);
    (w, h, small(opened, kind, levels(w, h)))
}

pub(super) fn small(opened: Opened, kind: Kind, levels: u32) -> Vec<u8> {
    let Opened {
        w,
        h,
        mut data,
        made,
    } = opened;
    if made == kind.number() {
        data.truncate(size_of(w, h, levels, kind.squeezed));
        return data;
    }
    assert!(made < 4, "squeezed, and not as it was asked for");
    data.truncate((w * h * 4) as usize);
    let data = with_mips(w, h, data, kind.srgb, levels);
    if kind.squeezed {
        squeeze(w, h, levels, &data)
    } else {
        data
    }
}

#[cfg(target_arch = "wasm32")]
pub(super) fn given(name: &str) -> Opened {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = longDetourPicture)]
        fn picture(name: &str) -> Vec<u8>;
    }
    let mut data = picture(name);
    if data.starts_with(b"RIFF") {
        return Opened::file(&data);
    }
    let sizes = data.split_off(data.len() - 12);
    let number = |i: usize| u32::from_le_bytes(std::array::from_fn(|k| sizes[i * 4 + k]));
    let (w, h, made) = (number(0), number(1), number(2));
    Opened { w, h, data, made }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_helpers_copies_are_the_games_own() {
        let (w, h) = (16, 8);
        let data: Vec<u8> = (0..w * h * 4).map(|i| (i * 37 % 251) as u8).collect();
        let opened = |made: u32, data: &[u8]| Opened {
            made,
            ..Opened::plain(w, h, data.to_vec())
        };
        for srgb in [true, false] {
            let whole = with_mips(w, h, data.clone(), srgb, 5);
            for squeezed in [true, false] {
                let kind = Kind { srgb, squeezed };
                let helper = if squeezed {
                    squeeze(w, h, 5, &whole)
                } else {
                    whole.clone()
                };
                for levels in [1, 3, 5] {
                    let own = small(opened(0, &data), kind, levels);
                    assert_eq!(small(opened(kind.number(), &helper), kind, levels), own);
                    // Made for the other kind: the game makes its own.
                    let other = Kind::whole(!srgb).number();
                    assert_eq!(small(opened(other, &whole), kind, levels), own);
                }
            }
        }
    }
}
