//! What every car is put together from, yours and the others'.

use super::{
    camper,
    coupe::{self, Shapes},
    ends,
    hazard::blinker,
    model::{self, Stance},
    outside::Empty,
    paint::{self, BULBS, GLASS, LENS_GLOW, PAINTS, Paints, TAIL_GLOW},
    panels::{PANELS, Panel},
    set::{Look, Set},
    shape::Shape,
    simple::{beam_mesh, ghost_mesh, in_each_paint, shade_mesh},
};
use crate::{
    dents::{Lamp, Metal},
    drivers::{DRIVERS, Place, who},
    glow::Glow,
    look::{Bends, CarMaterial},
};
use bevy::{light::NotShadowCaster, prelude::*};

/// How coarse the others are near you, metres.
const CLOSE_BY: f32 = 0.035;
/// And what's within, which one sees through glass.
const FROM_OUTSIDE: f32 = 0.14;

pub type Material = Handle<CarMaterial>;
/// On the road under it, and never bent.
type Flat = Handle<StandardMaterial>;

/// What every car is put together from, yours and the others'.
#[derive(Resource)]
pub struct Parts {
    pub yours: Set,
    pub stance: Stance,
    /// The steering wheel of an artist's car, round its middle, until it's hung up.
    pub steering: Option<Shape>,
    /// Paint, matte, chrome and glass of yours: with everything shut, and with holes.
    skins: [[Handle<Mesh>; 4]; 2],
    /// The same four of its left and its right door.
    panels: [[Look; 4]; PANELS],
    /// Its rear window on the left, which goes down.
    quarter: Handle<Mesh>,
    /// Coupe and camper.
    theirs: [Set; 2],
    /// Everybody in `DRIVERS`, at the wheel of each.
    drivers: [Vec<Handle<Mesh>>; 2],
    pub paints: Paints,
    shade: (Handle<Mesh>, Flat),
    /// The light of the others' headlamps on the road.
    beam: (Handle<Mesh>, Handle<Glow>),
    ghost: (Handle<Mesh>, Flat),
    /// The whole car as one mesh for each paint, and its lamps: for far away.
    far: [Vec<Handle<Mesh>>; 2],
    /// The same two without anybody in them, for those that are parked.
    pub empty: [Empty; 2],
    far_material: Material,
    far_lens: Handle<Mesh>,
    far_bulbs: Handle<Mesh>,
}

/// Which of `theirs` it is.
pub fn kind(looks: u32) -> usize {
    usize::from(::traffic::camper(looks))
}

/// Another car on the road, near enough to have wheels that turn.
#[derive(Component)]
pub struct OtherWheel(pub usize);

/// Whoever drives another car.
#[derive(Component)]
pub struct OtherDriver;

/// Tail lamps of another car: `lamp` is 0 for the glass, 1 for the bulbs.
#[derive(Component)]
pub struct OtherLamp(pub usize);

/// A whole car in each of the others' paints.
fn from_far(
    shapes: &Shapes,
    wheel: &(Shape, Shape),
    meshes: &mut Assets<Mesh>,
) -> Vec<Handle<Mesh>> {
    in_each_paint(shapes, wheel)
        .map(|mesh| meshes.add(mesh))
        .collect()
}

/// A panel as parts of its own: see `skin` for the order.
fn hung(panel: &Panel, paints: &Paints, meshes: &mut Assets<Mesh>) -> [Look; 4] {
    let mut mesh = |shape: &Shape| meshes.add(shape.clone().mesh());
    let mut matte = panel.matte.clone();
    matte.join(&panel.under);
    [
        Look::Metal(mesh(&panel.paint), paints.yours[0].clone()),
        Look::Metal(mesh(&matte), paints.yours[1].clone()),
        Look::Metal(mesh(&panel.chrome), paints.chrome.clone()),
        Look::Glass(mesh(&panel.glass), paints.glass.clone()),
    ]
}

/// Everybody who may sit there.
fn seated(place: &Place, meshes: &mut Assets<Mesh>) -> Vec<Handle<Mesh>> {
    let each = DRIVERS.iter().map(|by| meshes.add(place.taken(by).mesh()));
    each.collect()
}

/// Somebody else's, with fewer corners than yours.
fn close_by(
    shapes: &Shapes,
    wheel: &(Shape, Shape),
    paints: &Paints,
    meshes: &mut Assets<Mesh>,
) -> Set {
    let made_of = [&paints.lens, &paints.matte];
    Set::new(shapes, wheel, paints, made_of, |shape| {
        meshes.add(shape.simpler(CLOSE_BY).mesh())
    })
}

/// Yours with holes where its doors and lids are. Where nothing opens there's no second copy of it.
fn open(apart: &Shapes, own: &Set, meshes: &mut Assets<Mesh>) -> [Handle<Mesh>; 4] {
    if apart.panels[0].paint.positions.is_empty() {
        own.skins()
    } else {
        apart.open().map(|shape| meshes.add(shape.mesh()))
    }
}

/// Yours. It may have wheels of another kind at the back.
fn own(
    shapes: &Shapes,
    wheel: &(Shape, Shape),
    rear: Option<(Shape, Shape)>,
    paints: &Paints,
    meshes: &mut Assets<Mesh>,
) -> Set {
    let made_of = [&paints.your_lens, &paints.yours[1]];
    let mut own = Set::new(shapes, wheel, paints, made_of, |shape| {
        meshes.add(shape.clone().mesh())
    });
    own.rear = rear.map(|(tyre, rim)| {
        let whole = (meshes.add(tyre.mesh()), paints.yours[1].clone());
        [whole, (meshes.add(rim.mesh()), paints.chrome.clone())]
    });
    own
}

impl Parts {
    pub fn new(
        paints: Paints,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<CarMaterial>,
        plain: &mut Assets<StandardMaterial>,
        glows: &mut Assets<Glow>,
        bends: &Bends,
    ) -> Self {
        let model = model::model();
        let (mut coupe, mut camper) = (coupe::build(model.is_none()), camper::build());
        // In yours, the wheel is a part of its own: see seat.rs. Whoever drives is in you.rs.
        let wheel = ends::wheel();
        let (apart, your_wheel, rear, stance) = model.map_or_else(
            || (coupe.clone(), wheel.clone(), None, Stance::OURS),
            |model| (model.shapes, model.wheel, model.rear, model.stance),
        );
        coupe = coupe.shut();
        coupe.cabin = coupe.cabin.simpler(FROM_OUTSIDE);
        let yours = apart.shut();
        let (steering, quarter) = (coupe.wheel.clone(), coupe.quarter.clone());
        coupe.matte.join(&steering);
        coupe.glass.join(&quarter);
        let places = [Place::coupe(0.0), Place::camper()];
        let drivers = places.each_ref().map(|place| seated(place, meshes));
        let theirs = [&coupe, &camper].map(|shapes| close_by(shapes, &wheel, &paints, meshes));
        let empty = [&coupe, &camper].map(|shapes| Empty::new(shapes, &wheel));
        // From far away they are a part of the car.
        coupe.matte.join(&places[0].taken(&DRIVERS[0]));
        camper.matte.join(&places[1].taken(&DRIVERS[3]));
        let kinds = [&coupe, &camper];
        let own = own(&yours, &your_wheel, rear, &paints, meshes);
        let hang = |panel| hung(panel, &paints, meshes);
        let panels = apart.panels.each_ref().map(hang);
        let holes = open(&apart, &own, meshes);
        Self {
            skins: [own.skins(), holes],
            panels,
            quarter: meshes.add(yours.quarter.clone().mesh()),
            drivers,
            yours: own,
            stance,
            steering: Some(apart.wheel)
                .filter(|wheel| !wheel.positions.is_empty() && model::chosen()),
            theirs,
            far: kinds.map(|shapes| from_far(shapes, &wheel, meshes)),
            empty,
            far_material: materials.add(bends.on(StandardMaterial {
                perceptual_roughness: 0.4,
                ..default()
            })),
            far_bulbs: meshes.add(coupe.bulbs.simpler(0.03).mesh()),
            far_lens: meshes.add(coupe.lens.simpler(0.05).mesh()),
            beam: (
                meshes.add(beam_mesh()),
                glows.add(Glow {
                    colour: LinearRgba::BLACK,
                }),
            ),
            // Of the same kind as the shade, so there is no other shader to get ready.
            ghost: (
                meshes.add(ghost_mesh(&coupe, &wheel)),
                plain.add(paint::shade()),
            ),
            shade: (meshes.add(shade_mesh()), plain.add(paint::shade())),
            paints,
        }
    }

    /// Fills an empty entity with all of a car, `looks` choosing its paint.
    pub fn near(&self, car: &mut ChildSpawnerCommands, looks: u32) {
        let paint = &self.paints.all[1 + looks as usize % (PAINTS.len() - 1)];
        let theirs = &self.theirs[kind(looks)];
        theirs.body(car, (paint, &self.paints.amber), false);
        car.spawn((
            OtherDriver,
            Metal,
            NotShadowCaster,
            Mesh3d(self.drivers[kind(looks)][who(looks)].clone()),
            MeshMaterial3d(self.paints.matte.clone()),
        ));
        for i in 0..2 {
            car.spawn((
                OtherLamp(i),
                Lamp,
                Metal,
                NotShadowCaster,
                Mesh3d(theirs.tail[i].clone()),
                MeshMaterial3d(self.paints.tail[i][0].clone()),
            ));
        }
        for i in 0..4 {
            car.spawn((OtherWheel(i), Transform::default(), Visibility::default()))
                .with_children(|wheel| theirs.wheel(wheel, i));
        }
    }

    /// All of it in one mesh, for far away, with its colours in it.
    pub fn whole(&self, looks: u32) -> &Handle<Mesh> {
        let far = &self.far[kind(looks)];
        &far[looks as usize % far.len()]
    }

    /// The same in three pieces, without moving parts.
    pub fn far(&self, car: &mut ChildSpawnerCommands, looks: u32) {
        car.spawn((
            Metal,
            Mesh3d(self.whole(looks).clone()),
            MeshMaterial3d(self.far_material.clone()),
        ));
        car.spawn(blinker(&self.theirs[kind(looks)].amber, &self.paints.amber));
        for (mesh, material) in [
            (&self.far_lens, &self.paints.lens),
            (&self.far_bulbs, &self.paints.tail[1][0]),
        ] {
            car.spawn((
                Lamp,
                Metal,
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                NotShadowCaster,
            ));
        }
    }

    /// The mesh for a [`Skin`] of your car, with holes for what opens, or with all of it shut.
    pub fn skin(&self, which: usize, holes: bool) -> Option<Handle<Mesh>> {
        self.skins[usize::from(holes)].get(which).cloned()
    }

    /// One of your panels, see `car_body/panels.rs`: paint, matte, chrome and glass.
    pub fn panel(&self, which: usize) -> [Look; 4] {
        self.panels[which].clone()
    }

    /// The window of yours that goes down.
    pub fn quarter(&self) -> impl Bundle {
        (
            Metal,
            Mesh3d(self.quarter.clone()),
            MeshMaterial3d(self.yours.glass.1.clone()),
            NotShadowCaster,
        )
    }

    pub fn lamp(&self, lamp: usize, braking: bool) -> Material {
        self.paints.tail[lamp][usize::from(braking)].clone()
    }

    /// Lights the others' lamps for the night, 0 to 1, and all tail lamps with them.
    pub fn light(&self, materials: &mut Assets<CarMaterial>, glows: &mut Assets<Glow>, night: f32) {
        let mut glow = |material: &Material, glow: LinearRgba| {
            if let Some(mut material) = materials.get_mut(material) {
                material.base.emissive = glow;
            }
        };
        let on = (night / 0.5).clamp(0.0, 1.0);
        glow(&self.paints.lens, LENS_GLOW * (0.7 + 40.0 * on));
        for (lamp, idle, lit) in [(0, GLASS[0], 0.35), (1, BULBS[0], 3.0)] {
            glow(
                &self.paints.tail[lamp][0],
                TAIL_GLOW * (idle + (lit - idle) * on),
            );
        }
        if let Some(mut beam) = glows.get_mut(&self.beam.1) {
            beam.colour = LinearRgba::rgb(0.20 * on, 0.165 * on, 0.11 * on);
        }
    }

    pub fn beam(&self) -> impl Bundle {
        (
            Mesh3d(self.beam.0.clone()),
            MeshMaterial3d(self.beam.1.clone()),
            NotShadowCaster,
        )
    }

    pub fn ghost(&self) -> impl Bundle {
        (
            Mesh3d(self.ghost.0.clone()),
            MeshMaterial3d(self.ghost.1.clone()),
            NotShadowCaster,
        )
    }

    /// Fades the ghost near you, and says whether anything of it is left at this many metres.
    pub fn fade_ghost(&self, plain: &mut Assets<StandardMaterial>, far: f32) -> bool {
        // In steps, so that it's sent to the graphics card a few times and not in every frame.
        let clear = (((far - 3.0) / 9.0).clamp(0.0, 1.0) * 24.0).round() / 24.0 * 0.6;
        let colour = Color::srgba(0.70, 0.88, 1.0, clear);
        let same = |material: &StandardMaterial| material.base_color == colour;
        if !plain.get(&self.ghost.1).is_some_and(same)
            && let Some(mut material) = plain.get_mut(&self.ghost.1)
        {
            material.base_color = colour;
        }
        clear > 0.0
    }

    pub fn shade(&self) -> impl Bundle {
        (
            Mesh3d(self.shade.0.clone()),
            MeshMaterial3d(self.shade.1.clone()),
            NotShadowCaster,
        )
    }
}
