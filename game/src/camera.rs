//! The camera: behind the car, or on its bonnet (C changes). Much of what speed feels like is
//! made here: the view widens and falls back as the car goes, leans in bends and trembles.

mod glance;
mod room;
mod swing;
mod view;

pub use view::View;

use crate::{
    car_body::seat,
    drive::{Drive, DriveSet},
    world::TheRoad,
};
use bevy::prelude::*;
use car::Car;
use std::f32::consts::{PI, TAU};

/// The one camera. `sky.rs` gives it its look, this file moves it.
#[derive(Component)]
pub struct MainCamera;

/// Set by `--cam`: the camera stays where it is.
#[derive(Component)]
pub struct Fixed;

/// After this the camera is where it'll be this frame.
#[derive(SystemSet, Clone, PartialEq, Eq, Hash, Debug)]
pub struct CameraSet;

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<View>()
            .init_resource::<Rig>()
            .add_systems(PreStartup, spawn)
            .add_systems(
                Update,
                (view::change, glance::glance, follow)
                    .chain()
                    .in_set(CameraSet)
                    .after(DriveSet),
            );
    }
}

/// What the camera remembers from frame to frame.
#[derive(Resource, Default)]
pub struct Rig {
    /// Which way it looks, radians to the right of -Z; `None` until the first frame.
    heading: Option<f32>,
    swing: swing::Swing,
    /// Smoothed: the car's push forward (m/s²), its pull to the side, its speed.
    push: f32,
    pull: f32,
    speed: f32,
    height: f32,
    slope: f32,
    /// How far it looks into the bend, radians.
    lead: f32,
    glance: glance::Glance,
    time: f32,
}

/// How rough asphalt is to a wheel, metres.
const SMOOTH: f32 = 0.0015;

fn spawn(mut commands: Commands, shot: Option<Res<crate::shot::Shot>>, mut view: ResMut<View>) {
    if let Some(shot) = shot {
        *view = shot.view;
    }
    commands.spawn((
        MainCamera,
        Camera3d::default(),
        Projection::from(PerspectiveProjection {
            fov: room::STILL.view.to_radians(),
            near: 0.1,
            far: 6000.0,
            ..default()
        }),
        Transform::default(),
    ));
}

pub fn follow(
    drive: Res<Drive>,
    road: Res<TheRoad>,
    time: Res<Time>,
    view: Res<View>,
    mut rig: ResMut<Rig>,
    camera: Single<(&mut Transform, &mut Projection), (With<MainCamera>, Without<Fixed>)>,
) {
    let (mut transform, mut projection) = camera.into_inner();
    let (place, fov) = rig.step(&drive.car, drive.pose(), *view, time.delta_secs(), &road);
    *transform = place;
    if let Projection::Perspective(lens) = &mut *projection {
        lens.fov = fov.to_radians();
    }
}

/// How low the camera may go there: over the ground, and over a lake that the car is in.
fn lowest(road: &TheRoad, car: &Car, eye: Vec3) -> f32 {
    let land = road.0.height(eye.x, eye.z) + 0.6;
    if car.water.under > 0.0 {
        land.max(car.water.level + 1.2)
    } else {
        land
    }
}

impl Rig {
    /// It trembles with the road under it: nothing on asphalt, where a calm picture is what feels fast,
    /// and a lot on grass.
    fn shake(&self, car: &Car) -> Vec3 {
        let rough = car.wheels.iter().map(|w| w.rough).sum::<f32>() / 4.0;
        let shake =
            (rough - SMOOTH).max(0.0) * 1.2 * (self.speed / 20.0).min(1.5) + car.thump * 0.01;
        let wave = |a: f32, b: f32| (self.time * a).sin() * 0.6 + (self.time * b + a).sin() * 0.4;
        // It breathes a little, as if somebody held it.
        let breath = Vec3::new(wave(0.7, 0.43), wave(1.1, 0.61), 0.0) * 0.012;
        Vec3::new(wave(61.0, 37.0), wave(73.0, 43.0), 0.0) * shake + breath
    }

    /// Where the camera is this frame, and its field of view in degrees.
    fn step(
        &mut self,
        car: &Car,
        pose: Transform,
        view: View,
        dt: f32,
        road: &TheRoad,
    ) -> (Transform, f32) {
        let dt = dt.min(0.1);
        let ease = |seconds: f32| 1.0 - (-dt / seconds).exp();
        let speed = car.vel.length();

        let forward = pose.forward().with_y(0.0).normalize_or(Vec3::NEG_Z);
        // Between where the car points and where it goes, so a slide shows its side.
        let going = car.vel.with_y(0.0).normalize_or(forward);
        let share = 0.45 * ((car.speed() - 4.0) / 8.0).clamp(0.0, 1.0);
        let to = forward.lerp(going, share);
        let to = to.x.atan2(-to.z);

        // The first frame, or the car was put somewhere else.
        let first = self.heading.is_none() || (self.height - pose.translation.y).abs() > 2.0;
        let from = if first {
            to
        } else {
            self.heading.unwrap_or(to)
        };
        let turn = (to - from + PI).rem_euclid(TAU) - PI;
        let heading = from + self.swing.by(turn, dt);
        self.heading = Some(heading);
        let jump =
            |now: &mut f32, to: f32, by: f32| *now += (to - *now) * if first { 1.0 } else { by };
        jump(&mut self.push, -car.felt.z, ease(0.25));
        jump(&mut self.pull, car.felt.x, ease(0.22));
        jump(&mut self.speed, speed, ease(0.35));
        // It climbs with the road, not with the car's nose, so that diving and squatting show.
        let slope = if speed > 3.0 {
            car.vel.y / speed * car.speed().signum()
        } else {
            self.slope
        };
        jump(&mut self.slope, slope, ease(0.30));
        // Bumps reach the wheels, not the camera.
        jump(&mut self.height, pose.translation.y, ease(0.05));
        // Looks into the bend: the car moves to the outside and the road ahead comes into view.
        let lead = (car.yaw_rate() * 0.30).clamp(-0.17, 0.17) * (speed / 8.0).min(1.0);
        jump(&mut self.lead, lead, ease(0.35));
        self.time += dt;

        let shake = self.shake(car);
        let now = Quat::from_rotation_y(-heading - self.glance.now) * Vec3::NEG_Z;
        let room = room::room(self.speed, car.pushed);
        let fov = room.view;
        match view {
            View::Chase => {
                // Left behind when it pulls away, closer when it brakes.
                let back = room.back + self.push.clamp(-9.0, 6.0) * 0.08;
                let car_at = pose.translation.with_y(self.height);
                let up = room.up - self.slope * back * 0.8;
                let mut eye = car_at - now * back + Vec3::Y * up;
                eye.y = eye.y.max(lowest(road, car, eye));
                let look = car_at + now * 6.0 + Vec3::Y * (0.55 + self.slope * 6.0);
                let mut place = Transform::from_translation(eye + shake).looking_at(look, Vec3::Y);
                place.rotate_local_z(-self.pull * 0.006 + shake.x * 0.25);
                place.rotate_local_x(shake.y * 0.25);
                (place, fov)
            }
            View::Bonnet => {
                let eye = pose.transform_point(seat().bonnet);
                let mut place =
                    Transform::from_translation(eye + shake).with_rotation(pose.rotation);
                // Into the bend, as a driver looks.
                place.rotate_local_y(-self.lead * 0.25 - self.glance.now);
                (place, fov + 6.0)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use car::{Input, STEP};

    /// Drives with uneven frames, as a browser has, and says what the picture does:
    /// each frame's camera, and where the car is on it (-1 to 1 each way).
    fn film(
        at: f32,
        seconds: f32,
        view: View,
        mut keys: impl FnMut(f32, &Car, &TheRoad) -> Input,
    ) -> Vec<(f32, Transform, f32, Vec2)> {
        let road = TheRoad::default();
        let f = road.0.at(at);
        let mut car = Car::new(f.pos + f.right * 1.8, f.fwd, f.up);
        let mut before = car;
        let mut rig = Rig::default();
        let (mut left, mut now, mut frames) = (0.0, 0.0, vec![]);
        while now < seconds {
            let dt = [0.0166, 0.0150, 0.0184, 0.0167, 0.0333, 0.0166, 0.0166][frames.len() % 7];
            now += dt;
            left += dt;
            while left >= STEP {
                left -= STEP;
                before = car;
                car.step(&keys(now, &car, &road), &road);
            }
            let (a, b) = (before.model(), car.model());
            let t = left / STEP;
            let pose =
                Transform::from_translation(a.0.lerp(b.0, t)).with_rotation(a.1.slerp(b.1, t));
            let (place, fov) = rig.step(&car, pose, view, dt, &road);
            let seen = place
                .to_matrix()
                .inverse()
                .transform_point3(pose.translation + Vec3::Y * 0.6);
            let half = (fov.to_radians() * 0.5).tan();
            let on = Vec2::new(seen.x / 1.778, seen.y) / (-seen.z * half);
            frames.push((dt, place, fov, on));
        }
        frames
    }

    fn within(name: &str, value: f32, low: f32, high: f32) {
        println!("{name:<56} {value:8.3}   ({low} to {high})");
        assert!(
            (low..=high).contains(&value),
            "{name}: {value} not in {low}..{high}"
        );
    }

    const BRISK: robot::Style = robot::Style {
        make: &car::COUPE,
        way: road::Way::Long,
        lane: 1.8,
        top: 30.0,
        bends: 5.5,
    };

    /// The robot, with fingers that need an eighth of a second for each move.
    fn robot_drives() -> impl FnMut(f32, &Car, &TheRoad) -> Input {
        let (mut next, mut keys) = (0.0, Input::default());
        move |t, car, road| {
            if t >= next {
                next = t + 0.125;
                keys = robot::keys(car, &road.0, &BRISK);
            }
            keys
        }
    }

    #[test]
    fn the_picture_is_steady() {
        let film = film(5.0, 60.0, View::Chase, robot_drives());
        let sides: Vec<f32> = film.iter().map(|f| f.3.x).collect();
        let widest = sides.iter().fold(0.0f32, |a, b| a.max(b.abs()));
        within(
            "car's furthest from the middle of the picture",
            widest,
            0.0,
            0.22,
        );
        let (low, high) = film
            .iter()
            .skip(60)
            .fold((9.0f32, -9.0f32), |a, f| (a.0.min(f.3.y), a.1.max(f.3.y)));
        within("car's lowest place", low, -0.55, 0.0);
        within("car's highest place", high, -0.55, 0.05);
        // The car mustn't twitch on the screen when frames are uneven.
        let mut twitch = 0.0;
        for w in film[60..].windows(3) {
            let (v1, v2) = ((w[1].3 - w[0].3) / w[1].0, (w[2].3 - w[1].3) / w[2].0);
            twitch += (v2 - v1).length_squared();
        }
        within(
            "its twitching, picture heights/s",
            (twitch / film.len() as f32).sqrt(),
            0.0,
            0.12,
        );
        let (most, sudden) = turning(&film);
        within("fastest turning of the view, degrees/s", most, 10.0, 45.0);
        within("suddenness of it, degrees/s2", sudden, 5.0, 140.0);
    }

    /// Turning the whole view too suddenly makes people ill: how fast at most, in degrees a second,
    /// and how suddenly that changes.
    fn turning(film: &[(f32, Transform, f32, Vec2)]) -> (f32, f32) {
        let yaw = |t: &Transform| {
            let f = t.forward();
            f.x.atan2(-f.z).to_degrees()
        };
        let (mut most, mut sudden, mut last) = (0.0f32, 0.0, 0.0);
        for w in film.windows(2) {
            let rate = (yaw(&w[1].1) - yaw(&w[0].1)) / w[1].0;
            most = most.max(rate.abs());
            sudden += ((rate - last) / w[1].0).powi(2);
            last = rate;
        }
        (most, (sudden / film.len() as f32).sqrt())
    }

    #[test]
    fn the_bonnet_is_calm_too() {
        let (most, sudden) = turning(&film(5.0, 60.0, View::Bonnet, robot_drives()));
        within("fastest turning, degrees/s", most, 10.0, 45.0);
        within("suddenness of it, degrees/s2", sudden, 5.0, 140.0);
    }

    #[test]
    fn speed_and_brakes_show() {
        let film = film(5.0, 9.0, View::Chase, |t, car, road| {
            let keys = robot::keys(car, &road.0, &BRISK);
            if t < 6.0 {
                Input {
                    throttle: 1.0,
                    brake: 0.0,
                    ..keys
                }
            } else {
                Input {
                    throttle: 0.0,
                    brake: 1.0,
                    ..keys
                }
            }
        });
        let at = |t: f32| {
            let mut now = 0.0;
            film.iter()
                .find(|f| {
                    now += f.0;
                    now >= t
                })
                .unwrap()
        };
        let far = |t: f32| {
            let f = at(t);
            1.0 / (f.2.to_radians() * 0.5).tan()
        };
        within("view standing still, degrees", at(0.1).2, 60.0, 66.0);
        within(
            "view at the end of 6 s of full throttle",
            at(6.0).2,
            62.8,
            75.0,
        );
        within(
            "the car looks this much larger after braking",
            far(7.4) / far(6.0),
            1.02,
            1.4,
        );
    }
}
