//! A dog at the roadside. Say hello, and it comes along: beside you on foot, and on the back seat
//! with its head out of the window, and at the bow of the rowing boat (`dog/aboard.rs`). Its body is in `dog/body.rs`, how it moves in `dog/pose.rs`,
//! and what it does in `dog/does.rs`. The car doesn't feel it, so a replay is the same with it.

mod aboard;
mod body;
mod does;
mod head;
mod home;
mod pose;
mod seat;

use crate::{
    car_body::Quarter,
    drive::{Drive, DriveSet},
    early::{Early, Turn},
    lake::Stirred,
    look::Weather,
    person::{
        Skin,
        seen::{Seen, looks},
        talk::{self, Talk},
    },
    replay::Tape,
    shot::Shot,
    sound::Around,
    traffic::Others,
    walk::{Boat, WalkSet},
    world::TheRoad,
};
use aboard::{Afloat, Shore};
use bevy::{
    camera::{primitives::Aabb, visibility::NoAutoAabb},
    light::NotShadowCaster,
    mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes},
    prelude::*,
};
use body::{HIPS, JOINTS, REST};
use does::{Does, Dog, Says};
use pose::Pose;

pub struct DogPlugin;

impl Plugin for DogPlugin {
    fn build(&self, app: &mut App) {
        // Beside the long road's asphalt is on the race track's, and nobody should have to dodge it.
        if crate::track::is_alone() {
            return;
        }
        app.add_systems(Startup, spawn)
            .add_systems(PostStartup, begin.run_if(resource_exists::<Shot>))
            .add_systems(
                Update,
                (live, speak, hold)
                    .chain()
                    .after(DriveSet)
                    .after(WalkSet)
                    .before(talk::speak),
            );
    }
}

/// Metres: farther off it isn't drawn.
const SEEN: f32 = 160.0;
/// With its head out it goes as fast as this, metres a second; faster, or in the rain, it's in.
const WINDY: f32 = 33.0;
/// How far the window goes down, metres.
const DOWN: f32 = 0.34;

#[derive(Resource)]
struct Moss {
    dog: Dog,
    pose: Pose,
    clock: f32,
    /// How far its head is out of the window, 0 to 1.
    out: f32,
    whole: Entity,
    skin: Entity,
    joints: Vec<Entity>,
}

fn spawn(
    mut commands: Commands,
    (road, skin): (Res<TheRoad>, Res<Skin>),
    mut meshes: ResMut<Assets<Mesh>>,
    mut rests: ResMut<Assets<SkinnedMeshInverseBindposes>>,
) {
    let whole = commands
        .spawn((Transform::default(), Visibility::default()))
        .id();
    let pose = Pose::sits();
    let joints: Vec<Entity> = (0..JOINTS)
        .map(|i| commands.spawn((pose.joint(i), Visibility::default())).id())
        .collect();
    for (i, (on, _)) in REST.iter().enumerate() {
        let on = if i == HIPS { whole } else { joints[*on] };
        commands.entity(on).add_child(joints[i]);
    }
    let rest = REST.map(|(_, at)| Mat4::from_translation(-at)).to_vec();
    let skin = commands
        .spawn((
            Mesh3d(meshes.add(body::mesh())),
            MeshMaterial3d(skin.material.clone()),
            SkinnedMesh {
                inverse_bindposes: rests.add(rest),
                joints: joints.clone(),
            },
            Aabb {
                center: Vec3::new(0.0, 0.45, 0.0).into(),
                half_extents: Vec3::splat(0.85).into(),
            },
            NoAutoAabb,
        ))
        .id();
    commands.entity(whole).add_child(skin);
    commands.insert_resource(Moss {
        dog: Dog::waits(home::home(&road.0, 0)),
        pose,
        clock: 0.0,
        out: 0.0,
        whole,
        skin,
        joints,
    });
}

/// `--dog`: in the middle of something, for a picture.
fn begin(shot: Res<Shot>, road: Res<TheRoad>, drive: Res<Drive>, mut moss: ResMut<Moss>) {
    let Some(does) = shot.dog else { return };
    let dog = &mut moss.dog;
    let spot = road.0.beside(drive.s + 4.0, 0.6);
    dog.feet.at = spot;
    dog.yours = true;
    if does == 1 {
        dog.does = Does::Rides;
        moss.out = 1.0;
    } else if does == 2 {
        dog.does = Does::Follows;
        dog.feet.at = road.0.beside(drive.s, -2.5);
    } else if does == 3 {
        dog.does = Does::Rows;
    }
}

fn seen(at: Vec3, turned: Quat, going: Vec3) -> Seen {
    Seen { at, turned, going }
}

fn live(
    (drive, others, road): (Res<Drive>, Res<Others>, Res<TheRoad>),
    (time, tape, weather): (Res<Time>, Res<Tape>, Res<Weather>),
    (boat, lake): (Res<Boat>, Res<Stirred>),
    mut moss: ResMut<Moss>,
) {
    // Seeing a crash again, it sits as it sat.
    if tape.plays() {
        return;
    }
    let dt = time.delta_secs().min(0.05);
    moss.clock += dt;
    let pose = drive.pose();
    let car = seen(pose.translation, pose.rotation, drive.car.vel);
    let dog = &mut moss.dog;
    dog.shore = Shore {
        boat: boat.pose(&lake).map(|(at, turned)| Afloat {
            at,
            turned,
            yours: boat.aboard,
        }),
        jetty: boat.jetty,
    };
    dog.live(&road.0, &car, others.0.afoot, drive.s, dt);
    dog.mind(&road.0, &car, dt);
    for other in &others.0.others {
        let car = seen(other.car.pos, other.car.rot, other.car.vel);
        dog.mind(&road.0, &car, dt);
    }
    let fair = weather.wet < 0.25 && car.going.length() < WINDY && drive.car.water.under < 0.05;
    let out = if dog.does == Does::Rides && fair {
        dt
    } else {
        -1.6 * dt
    };
    moss.out = (moss.out + out).clamp(0.0, 1.0);
}

fn speak(
    moss: Res<Moss>,
    (keys, drive): (Res<ButtonInput<KeyCode>>, Res<Drive>),
    mut talk: ResMut<Talk>,
    mut around: ResMut<Around>,
    mut again: Local<f32>,
) {
    let dog = &moss.dog;
    match dog.says {
        Some(Says::Hello) => talk.say(
            "A dog, all by itself. The collar says MOSS, and nothing else.\nIt seems to have decided to come with you.".into(),
        ),
        Some(Says::Again) => talk.say("Moss! However did you get here?".into()),
        _ => {}
    }
    // It answers your horn too, a moment later.
    if dog.does == Does::Rides && keys.just_pressed(KeyCode::KeyH) {
        *again = moss.clock + 0.35;
    }
    let answers = *again > 0.0 && moss.clock > *again;
    if answers {
        *again = 0.0;
    }
    if dog.says.is_some() || answers {
        let ears = if drive.empty { 6.0 } else { 9.0 };
        let far = drive.car.pos.distance(dog.feet.at);
        around.now.ting = 3.0 + 0.9 * (ears / far.max(ears));
    }
}

/// How it holds itself, for what it does.
fn pose(moss: &Moss, car: &Seen, you: Vec3) -> Pose {
    let (dog, clock) = (&moss.dog, moss.clock);
    let wind = (car.going.length() / 20.0).min(1.0);
    if dog.seated() > 0.6 {
        let glance = 0.25 * (clock * 0.37).sin() + 0.15 * (clock * 0.91).sin();
        let ahead = Pose::rides().stretches(0.8).look(-0.55 + glance, 0.10);
        let inside = Pose::rides().look(-0.8 + 2.0 * glance, -0.05);
        let out = moss.out * moss.out * (3.0 - 2.0 * moss.out);
        return inside
            .towards(&ahead, out)
            .wags(clock, dog.glad, 0.2)
            .pants(clock, 0.4 + 0.6 * out)
            .ears(clock, 0.9 * wind * out, wind * out);
    }
    if dog.does == Does::Rows {
        // Out over the water, and now and then round at you.
        let round = ((clock * 0.45).sin() * 6.0 - 4.6).clamp(0.0, 1.0);
        let glance = 0.5 * (clock * 0.31).sin() + 0.2 * (clock * 0.83).sin();
        return Pose::sits()
            .look(glance.lerp(1.3, round), 0.05)
            .wags(clock, dog.glad.max(0.4 * round), 0.1)
            .pants(clock, 0.35)
            .ears(clock, 0.2, 0.1);
    }
    if dog.seated() + dog.afloat() > 0.0 {
        return Pose::moves(0.05, 6.0).wags(clock, 1.0, 0.4);
    }
    if dog.feet.fast > 0.1 {
        let fast = dog.feet.fast;
        return Pose::moves(dog.stride, fast)
            .wags(clock * 0.6, 0.3 + 0.5 * dog.glad, 0.55)
            .pants(clock, dog.puffs.max((fast / 6.0).min(1.0)))
            .ears(clock, (fast / 9.0).min(0.7), 0.0);
    }
    let stands = Pose::default();
    let settles = dog.still > 1.6 || dog.does == Does::Waits && dog.glad < 0.3;
    let rests = if settles { Pose::sits() } else { stands };
    let (_, turned) = dog.feet.stance();
    let eyes = dog.feet.at + Vec3::Y * 0.75;
    let (left, up) = looks(turned, eyes, you);
    let near = eyes.distance(you) < 45.0;
    let (left, up) = if near {
        (left, up)
    } else {
        (0.5 * (clock * 0.3).sin(), 0.0)
    };
    rests
        .look(left, up)
        .wags(clock, dog.glad, if settles { 0.1 } else { 0.6 })
        .pants(clock, dog.puffs.max(0.25 * dog.glad))
        .ears(clock, 0.25 * dog.glad, 0.0)
}

fn hold(
    mut commands: Commands,
    (drive, others, time): (Res<Drive>, Res<Others>, Res<Time>),
    mut moss: ResMut<Moss>,
    mut places: Query<&mut Transform, Without<Quarter>>,
    mut seen_by: Query<&mut Visibility>,
    mut window: Single<&mut Transform, With<Quarter>>,
    (early, mut inside): (Early, Local<Option<bool>>),
) {
    let at = drive.pose();
    let car = seen(at.translation, at.rotation, drive.car.vel);
    let you = others.0.afoot.unwrap_or(car.at) + Vec3::Y * 1.5;
    let (spot, turned) = moss.dog.stance(&car);
    // The first moments in any case, so that nobody waits for a shader.
    let near = spot.distance(you) < SEEN || early.getting_ready(Turn::Dog);
    if let Ok(mut seen) = seen_by.get_mut(moss.whole) {
        seen.set_if_neq(if near {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    // The car's own shadow hides its.
    let sits = moss.dog.seated() > 0.0;
    if *inside != Some(sits) {
        *inside = Some(sits);
        let mut skin = commands.entity(moss.skin);
        if sits {
            skin.insert(NotShadowCaster);
        } else {
            skin.remove::<NotShadowCaster>();
        }
    }
    let down = Vec3::new(0.05, -1.0, 0.0) * DOWN * (moss.out * 2.0).min(1.0);
    window.set_if_neq(Transform::from_translation(down));
    if !near {
        return;
    }
    // Its head goes out once the glass is down.
    let leans = Vec3::new(-0.14, 0.13, -0.09) * ((moss.out - 0.4) / 0.6).clamp(0.0, 1.0);
    let whole = Transform::from_translation(spot + car.turned * leans).with_rotation(turned);
    if let Ok(mut place) = places.get_mut(moss.whole) {
        place.set_if_neq(whole);
    }
    let wanted = pose(&moss, &car, you);
    let share = if early.starts() {
        1.0
    } else {
        1.0 - (-time.delta_secs() * 14.0).exp()
    };
    moss.pose = moss.pose.towards(&wanted, share);
    for (i, joint) in moss.joints.iter().enumerate() {
        if let Ok(mut place) = places.get_mut(*joint) {
            *place = moss.pose.joint(i);
        }
    }
}
