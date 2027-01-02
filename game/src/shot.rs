//! Takes a picture without a window: `--screenshot out.png [--at S] [--cam x,y,z,yaw,pitch |
//! --orbit yaw,pitch,distance] [--size WxH] [--frames N]`. It draws to an image, so it needs no screen, and a software Vulkan
//! driver (Mesa's lavapipe) is enough. The autopilot drives while the frames pass.

use crate::{
    camera::{Fixed, MainCamera, View},
    drive::{Drive, DriveSet},
    hitch::Near,
    look::{Weather, WeatherSet},
    quality::Quality,
    stand::placed,
    traffic::Others,
};
use bevy::{
    camera::RenderTarget,
    prelude::*,
    render::{
        render_resource::TextureFormat,
        view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk},
    },
    time::TimeUpdateStrategy,
};
use robot::crash::Kind;
use std::{str::FromStr, time::Duration};

#[derive(Resource, Clone)]
pub struct Shot {
    /// Where the picture goes, or the name of what's watched for flashes.
    pub path: String,
    /// Metres along the road where the car starts.
    pub at: f32,
    /// Its speed there, m/s.
    pub speed: f32,
    /// On foot: metres to the right of the car and ahead of it; turned right and up, degrees.
    pub walk: Option<[f32; 4]>,
    /// In the rowing boat: metres out, turned right and up, degrees.
    pub row: Option<[f32; 3]>,
    /// How much dust and mud is on the car.
    pub dirt: Option<[f32; 2]>,
    /// How far your doors, left and right, bonnet and boot lid are open, 0 to 1.
    pub open: Option<[f32; 4]>,
    /// The car is thrown into a slide.
    pub slide: bool,
    /// Metres to the first car in front; the first that comes towards you is twice as far.
    pub others: f32,
    /// What the first two look like, see `traffic::Other::looks`.
    pub looks: Option<u32>,
    /// `orbit` goes round this one of the others: 1 is the first.
    whom: usize,
    /// It runs into something, and starts right before that.
    pub crash: Option<Kind>,
    /// How many times as fast it runs into that.
    pub harder: f32,
    /// Seconds that have passed before the first frame.
    pub after: f32,
    /// It watches the crash once more, and is so many seconds into that.
    pub again: Option<f32>,
    /// What the light is like, if not what the game would make of it.
    pub weather: Option<Weather>,
    /// The graphics setting, if not normal.
    pub quality: Option<Quality>,
    /// Instead of taking a picture at the end, looks at every one of them for flashes, with the
    /// road's own time of day.
    pub watch: bool,
    /// Instead of a picture, drives this many laps and counts, see `laps.rs`.
    pub laps: u32,
    /// P is pressed on the third frame.
    photo: bool,
    /// A ghost drives so many metres ahead, see `ghost.rs`.
    pub ghost: Option<f32>,
    /// A hitchhiker 5 m ahead: which one, and 0 waits, 1 rides, 2 has arrived, 3 says hello, 4 at the camp, 5 in the café. `orbit` goes round them.
    pub hitch: Option<[f32; 2]>,
    /// Whoever stops after the crash got out so many seconds ago.
    pub visit: f32,
    /// The dog: 0 sits 4 m ahead, 1 rides, 2 runs beside the car.
    pub dog: Option<u32>,
    /// Seconds since the train on the far shore set out.
    pub train: Option<f32>,
    /// You and whoever is near have a hand up.
    pub greets: bool,
    /// With the speed and the key hints.
    hud: bool,
    /// Where it's seen from.
    pub view: View,
    camera: Option<Transform>,
    /// A camera that looks at the car: degrees round it (0 is behind), degrees up, metres away.
    orbit: Option<Vec3>,
    /// km/h on a bare straight: `yardstick.rs`.
    pub yardstick: Option<f32>,
    pub size: UVec2,
    pub frames: u32,
}

impl Shot {
    pub fn from_args() -> Option<Self> {
        let args: Vec<String> = std::env::args().skip(1).collect();
        if args.is_empty() {
            return None;
        }
        let mut shot = Shot {
            path: String::new(),
            at: 100.0,
            speed: 22.0,
            walk: None,
            row: None,
            dirt: None,
            open: None,
            slide: false,
            others: 150.0,
            looks: None,
            whom: 0,
            crash: None,
            harder: 1.0,
            after: 0.0,
            again: None,
            weather: None,
            quality: None,
            watch: false,
            laps: 0,
            photo: false,
            ghost: None,
            hitch: None,
            visit: 0.0,
            dog: None,
            train: None,
            greets: false,
            hud: false,
            view: View::Chase,
            camera: None,
            orbit: None,
            yardstick: None,
            size: UVec2::new(1280, 720),
            frames: 30,
        };
        let mut args = args.into_iter();
        while let Some(flag) = args.next() {
            let value = args.next().unwrap_or_else(|| usage());
            shot.set(&flag, &value);
        }
        if shot.path.is_empty() {
            usage();
        }
        Some(shot)
    }

    fn set(&mut self, flag: &str, value: &str) {
        match flag {
            "--screenshot" => self.path = value.into(),
            "--at" => self.at = number(value),
            "--ghost" => self.ghost = Some(number(value)),
            "--hitch" => self.hitch = Some(numbers(value)),
            "--dog" => self.dog = Some(number(value)),
            "--train" => self.train = Some(number(value)),
            "--visit" => self.visit = number(value),
            "--greet" => self.greets = value == "yes",
            "--flashes" => self.watch = value == "yes",
            "--laps" => {
                self.laps = number(value);
                self.path = "laps".into();
            }
            "--others" => self.others = number(value),
            "--crash" => self.crash = Some(Kind::named(value).unwrap_or_else(|| usage())),
            "--harder" => self.harder = number(value),
            "--after" => self.after = number(value),
            "--again" => self.again = Some(number(value)),
            "--looks" => self.looks = value.parse().ok(),
            "--whom" => self.whom = number(value),
            "--slide" => self.slide = value == "yes",
            "--weather" => {
                let [night, cloud, wet, flash] = numbers(value);
                self.weather = Some(Weather {
                    night,
                    cloud,
                    wet,
                    flash,
                    dull: 0.0,
                });
            }
            "--quality" => self.quality = Some(Quality::named(value).unwrap_or_else(|| usage())),
            "--speed" => self.speed = number(value),
            "--row" => self.row = Some(numbers(value)),
            "--dirt" => self.dirt = Some(numbers(value)),
            "--open" => self.open = Some(numbers(value)),
            "--walk" => self.walk = Some(numbers(value)),
            _ => self.see(flag, value),
        }
    }

    /// From where, and what lies over the picture.
    fn see(&mut self, flag: &str, value: &str) {
        match flag {
            "--view" => self.view = view(value),
            "--hud" => self.hud = value == "yes",
            "--photo" => self.photo = value == "yes",
            "--cam" => self.camera = placed(&numbers::<5>(value)),
            "--orbit" => {
                let [yaw, pitch, far] = numbers(value);
                self.orbit = Some(Vec3::new(yaw.to_radians(), pitch.to_radians(), far));
            }
            "--size" => {
                let (w, h) = value.split_once('x').unwrap_or_else(|| usage());
                self.size = UVec2::new(number(w), number(h));
            }
            "--yardstick" => self.yardstick = Some(number(value)),
            "--frames" => self.frames = number(value),
            _ => usage(),
        }
    }
}

fn view(name: &str) -> View {
    match name {
        "chase" => View::Chase,
        "bonnet" => View::Bonnet,
        _ => usage(),
    }
}

fn number<T: FromStr>(text: &str) -> T {
    text.parse().unwrap_or_else(|_| usage())
}

/// So many numbers with commas between them.
fn numbers<const N: usize>(text: &str) -> [f32; N] {
    let all: Vec<f32> = text.split(',').filter_map(|n| n.parse().ok()).collect();
    all.try_into().unwrap_or_else(|_| usage())
}

fn usage() -> ! {
    eprintln!(
        "long-detour                       drive, in a window\n\
         long-detour --screenshot out.png  take a picture, with no screen needed\n\
         \x20   --at S                      the car starts S metres along the road, 100 if left out\n\
         \x20   --speed V                   at V m/s, 22 if left out\n\
         \x20   --view chase|bonnet          where it's seen from\n\
         \x20   --walk right,ahead,turn,up  on foot, so far from the car; with --speed 0\n\
         \x20   --row out,turn,up           in the rowing boat of that mile, so far out; with --speed 0\n\
         \x20   --hud yes                   with the speed and the keys on it\n\
         \x20   --photo yes                 in photo mode\n\
         \x20   --ghost M                   with a ghost M metres ahead\n\
         \x20   --hitch N,D                 hitchhiker N: D is 0 waits, 1 rides, 2 has arrived, 3 says hello, 4 at the camp, 5 in the café\n\
         \x20   --dog D                     the dog: 0 sits 4 m ahead, 1 rides, 2 runs beside the car, 3 in the boat\n\
         \x20   --train T                   the train on the far shore set out T seconds ago\n\
         \x20   --visit T                   who stops after the crash got out T seconds ago\n\
         \x20   --greet yes                 you and the nearest driver have a hand up\n\
         \x20   --others M                  metres to the first car in front\n\
         \x20   --crash tree|rail|car|cones|bush|lake  starts a few seconds before that\n\
         \x20   --harder F                  F times as fast as that would be\n\
         \x20   --after T                   T seconds later than that\n\
         \x20   --again T                   then watches the crash once more, from T seconds on\n\
         \x20   --looks N                   what the first two look like; 0 to 5 are campers\n\
         \x20   --whom N                    --orbit looks at the Nth of the others\n\
         \x20   --slide yes                 throws it into a slide\n\
         \x20   --dirt dust,mud              on the car, each 0 to 1\n\
         \x20   --open left,right,bonnet,boot  how far they're open, each 0 to 1\n\
         \x20   --weather n,c,w,f           night, cloud, wet and lightning, each 0 to 1\n\
         \x20   --quality Q                 low, normal, high or ultra\n\
         \x20   --cam x,y,z,yaw,pitch       a camera that stays put; yaw 0 looks along -Z\n\
         \x20   --orbit yaw,pitch,distance  looks at the car; yaw 0 is from behind, 90 from its right\n\
         \x20   --flashes yes               no picture, but looks for flashes: see tools/flashes.sh\n\
         \x20   --laps N                    no picture, but drives N laps and says what grows\n\
         \x20   --yardstick KMH             on a bare straight in the rain, exactly so fast\n\
         \x20   --size WxH                  1280x720 if left out\n\
         \x20   --frames N                  frames of 1/30 s to run first, 30 if left out"
    );
    std::process::exit(2)
}

pub struct ShotPlugin(pub Shot);

impl Plugin for ShotPlugin {
    fn build(&self, app: &mut App) {
        #[cfg(not(target_arch = "wasm32"))]
        if self.0.watch {
            app.add_plugins(crate::flashes::FlashesPlugin);
        }
        #[cfg(not(target_arch = "wasm32"))]
        if self.0.laps > 0 {
            app.add_plugins(crate::laps::LapsPlugin);
        }
        app.insert_resource(self.0.clone())
            // The same time passes every run, so the same command gives the same picture.
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                // Nobody sees the laps: as few frames as the car's steps allow.
                if self.0.laps > 0 { 100 } else { 33 },
            )))
            .add_systems(Startup, aim)
            .add_systems(Update, orbit.after(DriveSet))
            .add_systems(
                Update,
                capture.run_if(|shot: Res<Shot>| !shot.watch && shot.laps == 0),
            )
            .add_systems(PreUpdate, press.after(bevy::input::InputSystems))
            // Last, over whatever the game has set.
            .add_systems(PostUpdate, weather.before(WeatherSet));
    }
}

fn press(shot: Res<Shot>, mut keys: ResMut<ButtonInput<KeyCode>>, mut frame: Local<u32>) {
    *frame += 1;
    if shot.photo && *frame == 3 {
        keys.press(KeyCode::KeyP);
    } else {
        keys.release(KeyCode::KeyP);
    }
}

fn weather(shot: Res<Shot>, mut now: ResMut<Weather>) {
    if let Some(weather) = shot.weather {
        *now = weather;
    }
}

fn orbit(
    shot: Res<Shot>,
    (others, near): (Res<Others>, Res<Near>),
    drive: Res<Drive>,
    mut camera: Single<(&mut Transform, &mut Projection), With<MainCamera>>,
) {
    let Some(Vec3 {
        x: yaw,
        y: pitch,
        z: far,
    }) = shot.orbit
    else {
        return;
    };
    let turn = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-pitch);
    let car = match shot
        .whom
        .checked_sub(1)
        .and_then(|i| others.0.others.get(i))
    {
        Some(other) => drive.between(&other.before, &other.car),
        None => drive.pose(),
    };
    let on_foot = near
        .hiker
        .as_ref()
        .filter(|one| shot.hitch.is_some() && !one.aboard());
    let car = on_foot.map_or(car, |one| {
        Transform::from_translation(one.feet.at + Vec3::Y * 0.3)
    });
    let from = car.transform_point(Vec3::Y * 0.62 + turn * Vec3::Z * far);
    *camera.0 =
        Transform::from_translation(from).looking_at(car.transform_point(Vec3::Y * 0.62), Vec3::Y);
    if let Projection::Perspective(lens) = &mut *camera.1 {
        lens.fov = 32f32.to_radians();
    }
}

#[derive(Resource)]
pub struct Target(pub Handle<Image>);

fn aim(
    mut commands: Commands,
    shot: Res<Shot>,
    mut images: ResMut<Assets<Image>>,
    mut camera: Single<(Entity, &mut Transform), With<MainCamera>>,
) {
    let image = images.add(Image::new_target_texture(
        shot.size.x,
        shot.size.y,
        TextureFormat::Rgba8UnormSrgb,
        None,
    ));
    if let Some(fixed) = shot.camera.or(shot.orbit.map(|_| Transform::default())) {
        *camera.1 = fixed;
        commands.entity(camera.0).insert(Fixed);
    }
    if shot.hud {
        commands.entity(camera.0).insert(IsDefaultUiCamera);
    }
    commands
        .entity(camera.0)
        .insert(RenderTarget::Image(image.clone().into()));
    commands.insert_resource(Target(image));
}

fn capture(mut commands: Commands, shot: Res<Shot>, target: Res<Target>, mut frame: Local<u32>) {
    *frame += 1;
    if *frame == shot.frames {
        commands
            .spawn(Screenshot::image(target.0.clone()))
            .observe(save_to_disk(shot.path.clone()))
            .observe(
                |_: On<ScreenshotCaptured>, mut exit: MessageWriter<AppExit>| {
                    exit.write(AppExit::Success);
                },
            );
    }
}
