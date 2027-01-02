//! Somebody on two legs: 16 joints, and how they're held when standing, walking or sitting. What the
//! body looks like is in `person/body.rs`. It faces -Z, as the cars do, and its feet are at 0.

mod body;
pub mod feet;
mod head;
pub mod seen;
pub mod talk;

pub use body::{Clothes, Hat, mesh, posed};

use crate::drive::DriveSet;
use bevy::{
    camera::{primitives::Aabb, visibility::NoAutoAabb},
    mesh::skinning::{SkinnedMesh, SkinnedMeshInverseBindposes},
    prelude::*,
};
use std::f32::consts::{FRAC_PI_2, TAU};

pub const JOINTS: usize = 16;

pub const HIPS: usize = 0;
pub const CHEST: usize = 1;
pub const HEAD: usize = 2;
/// Left, right.
pub const ARM: [usize; 2] = [3, 5];
pub const FOREARM: [usize; 2] = [4, 6];
pub const THIGH: [usize; 2] = [7, 10];
pub const SHIN: [usize; 2] = [8, 11];
pub const FOOT: [usize; 2] = [9, 12];
pub const FINGERS: [usize; 2] = [13, 14];
/// The rucksack. It belongs to nobody's back: a pose says where it is.
pub const PACK: usize = 15;

/// Metres: how tall somebody is, and how high their hips are.
pub const TALL: f32 = 1.76;
pub const HIP: f32 = 0.95;

/// Which joint each hangs on, and where it is when they stand with their arms down.
const REST: [(usize, Vec3); JOINTS] = [
    (HIPS, Vec3::new(0.0, 0.95, 0.0)),
    (HIPS, Vec3::new(0.0, 1.12, 0.01)),
    (CHEST, Vec3::new(0.0, 1.49, 0.01)),
    (CHEST, Vec3::new(-0.185, 1.395, 0.01)),
    (ARM[0], Vec3::new(-0.205, 1.115, 0.015)),
    (CHEST, Vec3::new(0.185, 1.395, 0.01)),
    (ARM[1], Vec3::new(0.205, 1.115, 0.015)),
    (HIPS, Vec3::new(-0.09, 0.90, 0.0)),
    (THIGH[0], Vec3::new(-0.095, 0.49, -0.005)),
    (SHIN[0], Vec3::new(-0.095, 0.085, 0.015)),
    (HIPS, Vec3::new(0.09, 0.90, 0.0)),
    (THIGH[1], Vec3::new(0.095, 0.49, -0.005)),
    (SHIN[1], Vec3::new(0.095, 0.085, 0.015)),
    (FOREARM[0], Vec3::new(-0.212, 0.80, 0.0)),
    (FOREARM[1], Vec3::new(0.212, 0.80, 0.0)),
    (HIPS, Vec3::new(0.0, 1.22, 0.20)),
];

/// How somebody holds themselves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// Metres the hips are lower or higher than when standing.
    pub lift: f32,
    /// Each joint's turn, from standing with the arms down.
    pub turns: [Quat; JOINTS],
    /// Where the rucksack is from where it is on the back.
    pub pack: Vec3,
}

impl Default for Pose {
    /// Stands, at ease.
    fn default() -> Self {
        let mut pose = Self {
            lift: 0.0,
            turns: [Quat::IDENTITY; JOINTS],
            pack: Vec3::ZERO,
        };
        for (i, out) in [-1.0, 1.0].into_iter().enumerate() {
            pose.turns[ARM[i]] = Quat::from_rotation_z(0.10 * out);
            pose.turns[FOREARM[i]] = Quat::from_rotation_x(0.22);
            pose.turns[FINGERS[i]] = Quat::from_rotation_z(-0.45 * out);
        }
        pose
    }
}

impl Pose {
    /// `share` of the way to another one.
    pub fn towards(&self, to: &Self, share: f32) -> Self {
        Self {
            lift: self.lift.lerp(to.lift, share),
            turns: std::array::from_fn(|i| self.turns[i].slerp(to.turns[i], share)),
            pack: self.pack.lerp(to.pack, share),
        }
    }

    /// Walks. `step` goes up by one with every two steps; `fast` is metres a second.
    pub fn walk(step: f32, fast: f32) -> Self {
        let mut pose = Self::default();
        let stride = (0.30 + 0.13 * fast).min(0.95);
        let runs = ((fast - 2.0) / 2.0).clamp(0.0, 1.0);
        for i in 0..2 {
            let t = (step + 0.5 * i as f32) * TAU;
            let swing = t.sin();
            // The knee bends while the foot is on its way forward.
            let bend = t.cos().max(0.0) * (0.75 + 0.7 * runs) + 0.08;
            pose.turns[THIGH[i]] = Quat::from_rotation_x(swing * stride + 0.06 + 0.2 * runs);
            pose.turns[SHIN[i]] = Quat::from_rotation_x(-bend);
            pose.turns[FOOT[i]] = Quat::from_rotation_x(0.35 * bend - 0.15 * swing.min(0.0));
            let out = [-1.0, 1.0][i];
            pose.turns[ARM[i]] =
                Quat::from_rotation_z(0.10 * out) * Quat::from_rotation_x(-swing * stride * 0.8);
            pose.turns[FOREARM[i]] = Quat::from_rotation_x(0.30 + 1.1 * runs);
        }
        pose.lift = -0.012 - 0.022 * (2.0 * step * TAU).cos() - 0.03 * runs;
        pose.turns[HIPS] = Quat::from_rotation_x(-0.04 - 0.10 * runs);
        pose.turns[CHEST] = Quat::from_rotation_y(0.10 * (step * TAU).sin());
        pose
    }

    /// The right arm out to the side, and its thumb up.
    pub fn thumb(mut self, clock: f32) -> Self {
        let sway = (clock * 1.3).sin() * 0.05;
        self.turns[ARM[1]] = Quat::from_rotation_z(1.12 + sway) * Quat::from_rotation_x(0.35);
        self.turns[FOREARM[1]] = Quat::from_rotation_z(0.30) * Quat::from_rotation_y(-FRAC_PI_2);
        self.turns[FINGERS[1]] = Quat::from_rotation_z(-1.75);
        self
    }

    /// The right hand up, and to and fro.
    pub fn wave(mut self, clock: f32) -> Self {
        let sway = (clock * 8.5).sin() * 0.30;
        self.turns[ARM[1]] = Quat::from_rotation_z(1.75) * Quat::from_rotation_x(0.2);
        self.turns[FOREARM[1]] =
            Quat::from_rotation_z(0.95 + sway) * Quat::from_rotation_y(-FRAC_PI_2 * 2.0);
        self.turns[FINGERS[1]] = Quat::IDENTITY;
        self
    }

    /// In a car's seat, the legs stretched out and the hands in the lap.
    pub fn sit() -> Self {
        let mut pose = Self::default();
        pose.turns[HIPS] = Quat::from_rotation_x(0.30);
        for i in 0..2 {
            let out = [-1.0, 1.0][i];
            pose.turns[THIGH[i]] = Quat::from_rotation_x(1.30) * Quat::from_rotation_z(0.10 * out);
            pose.turns[SHIN[i]] = Quat::from_rotation_x(-0.35);
            pose.turns[ARM[i]] = Quat::from_rotation_z(0.10 * out) * Quat::from_rotation_x(0.25);
            pose.turns[FOREARM[i]] = Quat::from_rotation_y(0.55 * out) * Quat::from_rotation_x(1.0);
        }
        pose.turns[HEAD] = Quat::from_rotation_x(-0.26);
        // On the back seat.
        pose.pack = Vec3::new(0.0, 0.20, 0.42);
        pose
    }

    /// On a log, the arms on the knees.
    pub fn rest(clock: f32) -> Self {
        let mut pose = Self {
            lift: -0.53,
            // Beside the log.
            pack: Vec3::new(-0.85, -0.33, 0.05),
            ..Self::default()
        };
        let lean = 0.16 + 0.01 * (clock * 1.7).sin();
        pose.turns[HIPS] = Quat::from_rotation_x(-lean);
        for i in 0..2 {
            let out = [-1.0, 1.0][i];
            pose.turns[THIGH[i]] =
                Quat::from_rotation_y(-0.16 * out) * Quat::from_rotation_x(1.72 + lean);
            pose.turns[SHIN[i]] = Quat::from_rotation_x(-1.72);
            pose.turns[ARM[i]] = Quat::from_rotation_x(0.75) * Quat::from_rotation_z(0.10 * out);
            pose.turns[FOREARM[i]] =
                Quat::from_rotation_y(0.35 * out) * Quat::from_rotation_x(0.95);
        }
        pose
    }

    /// Has no rucksack.
    pub fn unladen(mut self) -> Self {
        self.pack = Vec3::Y * -90.0;
        self
    }

    /// Looks so far to the left, and up, radians.
    pub fn look(mut self, left: f32, up: f32) -> Self {
        let (left, up) = (left.clamp(-1.25, 1.25), up.clamp(-0.6, 0.5));
        self.turns[CHEST] *= Quat::from_rotation_y(left * 0.25);
        self.turns[HEAD] =
            Quat::from_rotation_y(left * 0.75) * Quat::from_rotation_x(up) * self.turns[HEAD];
        self
    }

    /// Where joint `i` is, from the one it hangs on.
    fn joint(&self, i: usize) -> Transform {
        let (on, at) = REST[i];
        let at = match i {
            HIPS => at + Vec3::Y * self.lift,
            PACK => at - REST[on].1 + self.pack,
            _ => at - REST[on].1,
        };
        Transform::from_translation(at).with_rotation(self.turns[i])
    }

    /// Where a joint is in the whole body.
    fn whole(&self, i: usize) -> Transform {
        let here = self.joint(i);
        if i == HIPS {
            here
        } else {
            self.whole(REST[i].0) * here
        }
    }

    /// How each joint moves what hangs on it, from how a body is made.
    fn bones(&self) -> [Mat4; JOINTS] {
        std::array::from_fn(|i| self.whole(i).to_matrix() * Mat4::from_translation(-REST[i].1))
    }

    /// The lower of the two heels.
    #[cfg(test)]
    pub fn heel(&self) -> f32 {
        let heel = |i: usize| {
            let sole = Vec3::new(0.0, -REST[FOOT[i]].1.y, 0.07);
            self.whole(FOOT[i]).transform_point(sole).y
        };
        heel(0).min(heel(1))
    }

    /// The knuckles of the left or right hand.
    #[cfg(test)]
    pub fn hand(&self, side: usize) -> Vec3 {
        let palm = REST[FINGERS[side]].1 - REST[FOREARM[side]].1;
        self.whole(FOREARM[side]).transform_point(palm)
    }

    /// Puts the left or right hand there, the elbow low and outside, and closes it: the palm
    /// looks to `palm`.
    pub fn reach(&mut self, side: usize, to: Vec3, palm: Vec3) {
        let out = [-1.0, 1.0][side];
        let (arm, forearm) = (ARM[side], FOREARM[side]);
        let shoulder = self.whole(arm).translation;
        let upper = REST[forearm].1 - REST[arm].1;
        let lower = REST[FINGERS[side]].1 - REST[forearm].1;
        let (a, b) = (upper.length(), lower.length());
        let way = to - shoulder;
        let far = way.length().clamp((a - b).abs() + 0.01, a + b - 0.005);
        let way = way.normalize_or(Vec3::NEG_Z);
        // The triangle of shoulder, elbow and hand.
        let along = (a * a - b * b + far * far) / (2.0 * far);
        let aside = (a * a - along * along).max(0.0).sqrt();
        let low = Vec3::new(0.55 * out, -1.0, 0.1);
        let low = (low - way * low.dot(way)).normalize();
        let elbow = way * along + low * aside;
        let chest = self.whole(CHEST).rotation;
        let turned = Quat::from_rotation_arc(upper.normalize(), elbow.normalize());
        let hand = frame(way * far - elbow, palm) * frame(lower, Vec3::X * -out).inverse();
        self.turns[arm] = chest.inverse() * turned;
        self.turns[forearm] = turned.inverse() * hand;
        self.turns[FINGERS[side]] = Quat::from_rotation_z(-1.6 * out);
    }
}

/// Turned so that x points along `ahead`, and y to `side` as nearly as it can.
fn frame(ahead: Vec3, side: Vec3) -> Quat {
    let x = ahead.normalize();
    let y = side.reject_from_normalized(x).normalize();
    Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y)))
}

/// On the entity that is the whole person: how they hold themselves now.
#[derive(Component, Default)]
pub struct Held(pub Pose);

#[derive(Component)]
struct Joints(Vec<Entity>);

/// What all people share.
#[derive(Resource)]
pub struct Skin {
    pub material: Handle<StandardMaterial>,
    rest: Handle<SkinnedMeshInverseBindposes>,
}

/// Somebody in the world.
pub struct Person {
    /// To move; it has [`Held`].
    pub whole: Entity,
    /// Has the mesh. In a car or a house, give it `NotShadowCaster`: that saves half its triangles.
    pub skin: Entity,
}

pub struct PersonPlugin;

impl Plugin for PersonPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<talk::Talk>()
            .add_systems(PreStartup, prepare)
            .add_systems(Startup, talk::spawn)
            .add_systems(Update, talk::speak.after(DriveSet))
            .add_systems(PostUpdate, hold.before(TransformSystems::Propagate));
    }
}

fn prepare(
    mut commands: Commands,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut rests: ResMut<Assets<SkinnedMeshInverseBindposes>>,
) {
    commands.insert_resource(Skin {
        material: materials.add(StandardMaterial {
            perceptual_roughness: 0.85,
            reflectance: 0.3,
            ..default()
        }),
        rest: rests.add(REST.map(|(_, at)| Mat4::from_translation(-at)).to_vec()),
    });
}

impl Skin {
    /// Puts somebody in the world, standing.
    pub fn person(&self, commands: &mut Commands, body: Handle<Mesh>) -> Person {
        let whole = commands
            .spawn((Held::default(), Transform::default(), Visibility::default()))
            .id();
        let joints: Vec<Entity> = (0..JOINTS)
            .map(|i| {
                let at = Pose::default().joint(i);
                commands.spawn((at, Visibility::default())).id()
            })
            .collect();
        for (i, (on, _)) in REST.iter().enumerate() {
            let on = if i == HIPS { whole } else { joints[*on] };
            commands.entity(on).add_child(joints[i]);
        }
        let skin = commands
            .spawn((
                Mesh3d(body),
                MeshMaterial3d(self.material.clone()),
                SkinnedMesh {
                    inverse_bindposes: self.rest.clone(),
                    joints: joints.clone(),
                },
                // However they hold themselves, they're in here: behind your back they aren't drawn.
                Aabb {
                    center: Vec3::new(0.0, 0.9, 0.0).into(),
                    half_extents: Vec3::splat(1.3).into(),
                },
                NoAutoAabb,
            ))
            .id();
        commands
            .entity(whole)
            .insert(Joints(joints))
            .add_child(skin);
        Person { whole, skin }
    }
}

fn hold(
    people: Query<(&Held, &Joints), Changed<Held>>,
    mut places: Query<&mut Transform, Without<Held>>,
) {
    for (held, joints) in &people {
        for (i, joint) in joints.0.iter().enumerate() {
            if let Ok(mut place) = places.get_mut(*joint) {
                *place = held.0.joint(i);
            }
        }
    }
}
