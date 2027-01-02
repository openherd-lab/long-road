//! How everything looks: `sky.rs` the light, `ground.rs` the road, the land and the water,
//! `plants.rs` what grows. They share `light.wesl`, so near and far agree on sun and haze.

mod along;
mod bend;
mod blades;
mod bloom;
mod casters;
mod cubes;
mod far_map;
mod fireflies;
mod glass;
mod grid;
mod ground;
mod lie;
mod made;
mod mirror;
pub mod photo;
mod picture;
mod plants;
mod scans;
mod skies;
mod sky;
mod slab;
mod surroundings;
mod verge;
mod weather;

pub use bend::{Bends, CarMaterial, Part, tag as bent_tag, without};
pub use glass::{Cracks, GlassMaterial};
pub use ground::{Skins, WIDE};
pub use mirror::{Mirror, NOT_MIRRORED};
pub use sky::{ONLY_SHADOWS, sun_direction};
pub use surroundings::FOR_PAINT;
pub use weather::{Always, Lit, Live, Weather, WeatherSet};

use bevy::{prelude::*, shader::load_shader_library};

pub struct LookPlugin;

impl Plugin for LookPlugin {
    fn build(&self, app: &mut App) {
        load_shader_library!(app, "light.wesl");
        load_shader_library!(app, "sums.wesl");
        for (word, grey) in [("halfgrey", 0.5), ("grey", 1.0)] {
            if leaves_out(word) {
                app.insert_resource(Always::grey(grey));
            }
        }
        app.add_plugins((
            weather::WeatherPlugin,
            sky::SkyPlugin,
            (casters::CastersPlugin, far_map::FarMapPlugin),
            ground::GroundPlugin,
            (plants::PlantsPlugin, blades::BladesPlugin),
            (scans::ScansPlugin, verge::VergePlugin, made::MadePlugin),
            fireflies::FirefliesPlugin,
            bend::BendPlugin,
            glass::GlassPlugin,
            (mirror::MirrorPlugin, surroundings::SurroundingsPlugin),
            (picture::PicturePlugin, photo::later::LaterPlugin),
        ));
        from_folder(app);
    }
}

/// With `LONG_DETOUR_SHADERS=game/src/look`, or `?looks=looks/` in the page's address, the shaders
/// come from that folder, so that trying a change to one needs no build.
fn from_folder(app: &App) {
    use bevy::asset::io::embedded::EmbeddedAssetRegistry;
    let world = app.world();
    for (name, text) in given() {
        let place = format!("long_detour/look/{name}");
        world.resource::<EmbeddedAssetRegistry>().insert_asset(
            place.clone().into(),
            place.as_ref(),
            text.into_bytes(),
        );
        // One of them may have been read already.
        world
            .resource::<AssetServer>()
            .reload(format!("embedded://{place}"));
    }
}

/// The names and texts of the shaders in that folder.
#[cfg(not(target_arch = "wasm32"))]
fn given() -> Vec<(String, String)> {
    let Ok(folder) = std::env::var("LONG_DETOUR_SHADERS") else {
        return Vec::new();
    };
    let files = std::fs::read_dir(&folder).expect("LONG_DETOUR_SHADERS is a folder");
    files
        .flatten()
        .filter_map(|file| {
            let name = file.file_name().into_string().ok()?;
            let shader = name.ends_with(".wesl");
            shader.then(|| {
                let text = std::fs::read_to_string(file.path());
                (name, text.expect("a shader can be read"))
            })
        })
        .collect()
}

/// The page has read them before the game starts: web/looks.js.
#[cfg(target_arch = "wasm32")]
fn given() -> Vec<(String, String)> {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = longDetourLooks)]
        fn long_detour_looks() -> Vec<String>;
    }
    let mut both = long_detour_looks().into_iter();
    std::iter::from_fn(|| Some((both.next()?, both.next()?))).collect()
}

/// Whether `?try=` in the page's address (or `LONG_DETOUR_TRY`, without a page) has this word, for
/// measuring what a part of the picture costs: `nopicture`, `noshafts`, `nobloom`, `nomsaa` (one sample a pixel; `fxaa` with it smooths edges afterwards), `noshadow`,
/// `map2048` (a smaller shadow map), `near35` (full trees less far), `branches0` (only their far pictures), `branches2` (full trees twice as far), `nograss`, `noblades` (only its photographed tufts), and in the storm
/// `norain`, `nosplash`, `nospray`, `nocloud` (our materials see no storm clouds) and `nowet` (nor
/// a wet road). `fireworks` has them at once by the fjord, `boat` starts in the rowing boat. `ghost` adds one: a ghost right ahead all the time.
/// `grey` and `halfgrey`: an overcast day on the long road, and half of one. `early`: the race track's
/// photographs come one by one even if the game begins there.
/// `world`: the race track lies beside the long road, with a side road up to it.
/// `allhidden`: what the stand hides is drawn too. `farmirror`: the wet road mirrors what's far off as well. `nobreath`: no steam from the exhaust.
#[cfg(target_arch = "wasm32")]
pub fn leaves_out(word: &str) -> bool {
    use wasm_bindgen::prelude::*;
    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_name = longDetourTry)]
        fn long_detour_try(word: &str) -> bool;
    }
    long_detour_try(word)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn leaves_out(word: &str) -> bool {
    std::env::var("LONG_DETOUR_TRY").is_ok_and(|words| words.split(',').any(|w| w == word))
}

#[cfg(test)]
mod tests {
    use std::{fs, path::Path};

    /// Every line of our shaders that takes `pow` itself.
    fn bare_powers(folder: &Path, found: &mut Vec<String>) {
        for entry in fs::read_dir(folder).expect("a folder") {
            let path = entry.expect("a file").path();
            if path.is_dir() {
                bare_powers(&path, found);
            } else if path.extension().is_some_and(|end| end == "wesl")
                && !path.ends_with("look/sums.wesl")
            {
                let text = fs::read_to_string(&path).expect("a text");
                let bare = |line: &str| {
                    let code = line.split("//").next().unwrap_or("");
                    code.split(|c: char| !c.is_alphanumeric() && c != '_')
                        .any(|word| word == "pow")
                };
                let lines = text.lines().enumerate().filter(|(_, line)| bare(line));
                found.extend(lines.map(|(i, _)| format!("{}:{}", path.display(), i + 1)));
            }
        }
    }

    #[test]
    fn no_shader_takes_a_power_that_is_no_number_on_some_cards() {
        let mut found = Vec::new();
        bare_powers(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
            &mut found,
        );
        assert!(
            found.is_empty(),
            "`power` or `squared` from look/sums.wesl instead of `pow`: {found:#?}"
        );
    }
}
