//! You, at the wheel: seen through the windows.

use crate::{
    car_body::from_artist,
    drive::{Drive, DriveSet},
    drivers::Place,
    greet::Greets,
    person::{self, Clothes, HEAD, Hat, Held, Person, Pose, Skin},
};
use bevy::{light::NotShadowCaster, prelude::*};

pub struct YouPlugin;

impl Plugin for YouPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn)
            .add_systems(Update, sit.after(DriveSet));
    }
}

const CLOTHES: Clothes = Clothes {
    skin: 0xc79a7c,
    hair: 0x2a1b13,
    long: 0.0,
    hat: Hat::None,
    jacket: 0x37424c,
    trousers: 0x2b2d33,
    shoes: 0x3b2a20,
    pack: 0x2b2d33,
};

#[derive(Resource)]
struct You(Person);

fn spawn(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, skin: Res<Skin>) {
    let body = meshes.add(person::mesh(&CLOTHES));
    let person = skin.person(&mut commands, body);
    // The car's own shadow hides theirs.
    commands.entity(person.skin).insert(NotShadowCaster);
    commands.insert_resource(You(person));
}

/// How they sit: `steer` is how far the front wheels point to the right, and `push` how hard the
/// road pushes, to the right and ahead, in g. `greets` is how far a hand is up, 0 to 1.
fn at_the_wheel(steer: f32, push: Vec2, greets: f32) -> Pose {
    let lean = Quat::from_rotation_z(push.x * 0.05) * Quat::from_rotation_x(push.y * 0.05);
    let place = Place::yours(steer);
    // In a tight bend both hands stay where they are.
    let up = greets * (1.0 - (steer.abs() - 0.10) / 0.06).clamp(0.0, 1.0);
    let mut pose = place.greets(place.sits(lean), up, 0.0).unladen();
    // Into the bend, before the car gets there.
    pose.turns[HEAD] = Quat::from_rotation_y((-steer * 1.6).clamp(-0.5, 0.5)) * pose.turns[HEAD];
    pose
}

fn sit(
    (drive, you): (Res<Drive>, Res<You>),
    greets: Res<Greets>,
    time: Res<Time>,
    mut people: Query<(&mut Transform, &mut Visibility, &mut Held)>,
    mut push: Local<Vec2>,
) {
    let Ok((mut at, mut seen, mut held)) = people.get_mut(you.0.whole) else {
        return;
    };
    // There's no seat for them yet in the CarConcept.
    seen.set_if_neq(if drive.empty || from_artist() {
        Visibility::Hidden
    } else {
        Visibility::Visible
    });
    if drive.empty {
        return;
    }
    let car = &drive.car;
    let pose = drive.pose();
    *at = pose * Transform::from_translation(Place::yours(0.0).seat);
    let felt = Vec2::new(car.felt.x, car.felt.z) / 9.81;
    let share = 1.0 - (-time.delta_secs() * 5.0).exp();
    *push = push.lerp(felt.clamp_length_max(2.0), share);
    let steer = (car.wheels[0].steer + car.wheels[1].steer) / 2.0;
    held.0 = at_the_wheel(steer, *push, greets.your_hand());
}
