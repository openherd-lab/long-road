//! Long Detour: one car and a road. Each file is one plugin; `world.rs` and `drive.rs` hold
//! what they share. `--screenshot out.png` takes a picture instead of opening a window.

mod beside;
mod birds;
mod bushes;
mod cafe;
mod camera;
mod camp;
mod car_body;
mod clock;
mod dents;
mod dirt;
mod dog;
mod drive;
mod drivers;
mod early;
mod fire;
mod fireworks;
#[cfg(not(target_arch = "wasm32"))]
mod flashes;
mod front;
mod ghost;
mod glow;
mod greet;
mod hitch;
mod hud;
mod jump;
mod lake;
#[cfg(not(target_arch = "wasm32"))]
mod laps;
mod lettering;
mod lighthouse;
mod look;
mod marks;
mod night;
#[cfg(target_arch = "wasm32")]
mod page_words;
mod person;
mod photo_mode;
mod quality;
mod radio;
mod replay;
mod roadside;
mod rumble;
mod shaken;
mod shore;
mod shot;
mod sound;
mod sparks;
mod stand;
mod storm;
mod touch;
mod track;
mod traffic;
mod train;
mod tumble;
mod visit;
mod walk;
mod world;
mod yardstick;
mod you;

use bevy::{
    app::ScheduleRunnerPlugin,
    prelude::*,
    render::RenderPlugin,
    window::{ExitCondition, PresentMode},
    winit::WinitPlugin,
};

/// None for a picture.
fn window(taking_picture: bool) -> WindowPlugin {
    WindowPlugin {
        primary_window: (!taking_picture).then(|| Window {
            title: "Long Detour".into(),
            canvas: Some("#game".into()),
            fit_canvas_to_parent: true,
            prevent_default_event_handling: true,
            present_mode: PresentMode::AutoVsync,
            ..default()
        }),
        exit_condition: if taking_picture {
            ExitCondition::DontExit
        } else {
            ExitCondition::OnAllClosed
        },
        ..default()
    }
}

fn main() {
    let shot = shot::Shot::from_args();
    let taking_picture = shot.is_some();

    let plugins = DefaultPlugins
        .set(window(taking_picture))
        .set(RenderPlugin {
            // A picture must not be taken while shaders are still compiling.
            synchronous_pipeline_compilation: taking_picture,
            ..default()
        });
    // There the page writes the words.
    #[cfg(target_arch = "wasm32")]
    let plugins = plugins.disable::<bevy::ui_render::UiRenderPlugin>();

    let mut app = App::new();
    if let Some(shot) = shot {
        app.add_plugins(plugins.disable::<WinitPlugin>())
            .add_plugins(ScheduleRunnerPlugin::default())
            .add_plugins(shot::ShotPlugin(shot));
    } else {
        app.add_plugins(plugins);
    }
    #[cfg(target_arch = "wasm32")]
    app.add_plugins(page_words::PageWordsPlugin);
    app.add_plugins(game).run();
}

/// Everything there is in the world, each a plugin of its own. A group holds 15 at most.
fn game(app: &mut App) {
    app.add_plugins((
        (
            world::WorldPlugin,
            quality::QualityPlugin,
            front::FrontPlugin,
            early::EarlyPlugin,
            clock::ClockPlugin,
        ),
        drive::DrivePlugin,
        camera::CameraPlugin,
        hud::HudPlugin,
        look::LookPlugin,
        marks::MarksPlugin,
        sound::SoundPlugin,
        radio::RadioPlugin,
        night::NightPlugin,
        roadside::RoadsidePlugin,
        storm::StormPlugin,
        car_body::CarBodyPlugin,
        photo_mode::PhotoModePlugin,
        traffic::TrafficPlugin,
        dents::DentsPlugin,
    ))
    .add_plugins((
        bushes::BushesPlugin,
        dirt::DirtPlugin,
        lake::LakePlugin,
        rumble::RumblePlugin,
        shaken::ShakenPlugin,
        sparks::SparksPlugin,
        fire::FirePlugin,
        replay::ReplayPlugin,
        ghost::GhostPlugin,
        birds::BirdsPlugin,
    ))
    .add_plugins((
        hitch::HitchPlugin,
        jump::JumpPlugin,
        stand::StandPlugin,
        yardstick::YardstickPlugin,
        track::TrackPlugin,
    ))
    .add_plugins((
        walk::WalkPlugin,
        camp::CampPlugin,
        cafe::CafePlugin,
        dog::DogPlugin,
        train::TrainPlugin,
        lighthouse::LighthousePlugin,
        shore::ShorePlugin,
        fireworks::FireworksPlugin,
    ));
}
