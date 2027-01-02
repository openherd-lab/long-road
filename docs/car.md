# The car

How it drives, what a crash does to it, and racing yourself.

## How it feels

What all cars share is in `crates/car/src/tune.rs`. What each has for itself (weight, springs, engine, gears) is in `crates/car/src/make.rs`: the blue coupe is light and likes to rev, the pickup is heavy and pushes from far down. Change a number, then:

```sh
cargo test -p car -- --nocapture --test-threads=1        # seconds, no screen
cargo test -p long-detour camera -- --nocapture            # how steady the picture is
```

The first prints what a driver would notice: acceleration, braking, how fast it answers a key, how far it leans and slides, what a rail or a tree does to it. It also lets nine simulated people, from quick to sleepy, drive Mile 1 with on/off keys, and says who crashed, how often they had to press, and how much they were thrown about.

## Crashes

Cars fold where they're hit, yours and theirs. Each has a cage of 135 points (`crates/wreck`) with bars that give way: a harder hit folds more, takes up more of the blow, and leaves a car that drives like it. The graphics card bends the fine metal, and its shadow, along with the cage (`game/src/look/bend.rs`). A car nobody has hit skips all of that. A bumper hangs after a knock and falls off after a harder one. Metal that scrapes throws sparks (`game/src/sparks.rs`). R puts you back on the road in a whole car. That's `game/src/dents.rs`; to look at one, add `--crash tree --after 5` (or `rail`, or `car`) to the picture command above. The physics is by tidy-pepper-76, drawing it by silver-cocoa-53.

The doors open when you get in or out. A crash that bends the frame round a door, the bonnet or the boot lid, or folds the metal against it, springs its latch: then it swings with every move of the car. The wind gets under a sprung bonnet: from about 80 km/h it stands up before the windscreen, and at 110 it flies off. A worse crash tears any of them off, and so does a tree that catches an open door (`game/src/dents/panels.rs`, by tidy-pepper-76).

Hit a tree with one corner at 70 km/h or more and the wheel comes off. It rolls on alone, as fast as you were, leans over when it gets slow and lies down. The car goes on, on a bare hub that scrapes and throws sparks: lower there, pulling to that side, and with no help from the electronics, but you can limp away in it. Hit the same tree square in the middle and all four stay on, as the front takes the blow. What decides is how far the metal round the wheel's mount has moved (`crates/car/src/bent.rs`, `stubs.rs`); what you see of it is in `game/src/dents/wheels.rs` and `hub.rs`. A car with all its wheels costs nothing more than before. To look at one: `?crash=corner`. By tidy-pepper-76.

The race car's nose is of carbon, and breaks where others fold: left, middle and right piece come off one by one, with a jagged edge where they were, and lie on the road (`game/src/dents/brittle.rs`, by tidy-pepper-76). The steel cars lose a front wing the same way, once the metal over the wheel has moved a third of a metre: behind it are a pressed panel and the wheel's housing (`behind_wing` in `game/src/look/bent.wesl`). Steel gives way too where a crash has drawn it out most: it splits along a fold, with a bare lip bent up on both sides (`split` in `game/src/look/torn.wesl`). In the `low` setting a wreck has the same folds and splits, without the fine scratches (`torn_plainly`).

For eight seconds after a crash, V shows it again: slowly, and from the roadside. Nothing is filmed. The same crash always comes out the same, so the game keeps a copy of all cars from a moment before and drives them again (`game/src/replay.rs`); a test checks that the second time is the first to the last bit. In a picture: `--crash tree --after 6 --again 2.6`. Made by silver-cocoa-53.

The metal between the cage's points stays flat and folds along hard lines, and a car's face is hard parts side by side: lamps, grille and three lengths of bumper are pushed in and turned, and only the strips between them fold. Up close, squeezed metal breaks into flat pieces with sharp folds between them. The paint cracks along the folds, and scratches go down to primer and steel (`game/src/look/torn.wesl`, by tidy-pepper-76).

A tree that's hit shakes and drops leaves (`game/src/shaken.rs`, by tidy-pepper-76).

## Dirt

Gravel leaves dust on your car and grass leaves mud, most of it low down and behind the wheels; wet gravel does as well. Heavy rain washes it off, a lake does it in seconds, and R brings a clean one. How much there is of it: `game/src/dirt.rs`; where it sits: `soiled` in `game/src/look/bent_car.wesl`. For a picture: `--dirt 0.4,0.9` (dust, mud). By tidy-pepper-76.

The tyres pick it up as well. Back on the road they leave tracks, and hold a little less until they've run clean, which takes some twenty metres (`SOIL_COSTS` and the two after it in `crates/car/src/tune.rs`).


## What the car mirrors

Paint, chrome and windows of your car mirror what really stands round it: the woods in the door, the road in the sills. `look/surroundings.rs` has a small camera in the middle of the car that draws one side of a cube of 128 pixels in every second frame (in `ultra` in every one), five sides in turn. Racing games have long done it like that, and so does Project Endurance. Four things keep it cheap:

- It has the same settings as your own camera, so no shader has to be made for it.
- Your own car isn't in it (that was 117,000 triangles for every side), nor what's further off than 300 m.
- Every tree in it is its flat far picture, without branches.
- The sky isn't in it. Where nothing stands, the paint mirrors the sky's photograph, which is sharper than any small cube.

`look/surroundings.wesl` looks it up for the metal and the glass. In `low`, and on everybody else's car, `skyline` in `around.wesl` guesses a line of trees instead. `?try=noround` shows yours without it. By tidy-pepper-76.

## Race yourself

A mile driven from its start to its end has a time, and your best drive comes back as a see-through car. `T` begins the mile again, with the same traffic every time. Put back on the road, or more than 12 m beside it, a mile doesn't count. `game/src/ghost.rs` draws it, `game/src/ghost/run.rs` says what counts, and the browser keeps the best ones for each player (`web/keep.js`); nothing is sent anywhere. By brisk-sage-99.

## Rumble

A gamepad rumbles on gravel and grass, when the tyres slide and when you hit something, in browsers that can do that (`game/src/rumble.rs`). An Android phone buzzes when you leave the road or hit something.

## Your car, and how to add another

Everybody starts with the **Iron Howl V8**, a pickup modelled by dark_igorek; another one can be chosen in the menu, and is kept (licences and changes in [sources.md](sources.md)). `?car=ironvale` has the Ironvale GT 1969 by TimBorozdin, `?car=concept` Eric Chadwick's CarConcept instead, and `?car=ours` the coupe made in code; without a browser it's `LONG_DETOUR_CAR=concept`.

An artist's car is packed once, on your own computer: `tools/ironvale.py MODEL.glb RAW.bin`, then `tools/car_steps.py RAW.bin game/assets/car/ironvale.bin`. The first script

- turns each part into one of our materials: paint, chrome, glass, lamps, or matte with a stuff such as leather or rubber. So the car bends, gets dirty and loses its glass like the one made in code, and its colour can be changed;
- keeps its painted shade in the corners, so there are no textures;
- looks at it from seventy sides and leaves out what nobody can see. What only shows when something is open, such as the engine, is kept apart and drawn only then;
- takes away triangles where nobody misses them. Yours may have about 100,000, with its wheels.

The second makes the file up to a fifth smaller to download and changes no corner, which it checks itself: it writes of each number only how far it is from the one before, and of a normal only two sides, as the third follows from them. `car_body/packed.rs` reads it.

**Calm metal.** What a car mirrors shows every dent in it. `python tools/zebra.py OUT.png RAW.bin` draws it (`car_steps.py --back` makes a raw one from the game's) under even stripes: they should run in long, calm lines. So each corner that `tools/car.py` keeps gets the normal from exactly its place on the original, the rear quarters and the bumpers keep nearly all their triangles, and the bonnet, which has two soft humps in the original, gets a new surface from `tools/ironvale_skin.py`.

**Thin lines.** Trim of chrome, and the joint round a door or the bonnet, are thinner than a pixel from a few metres away, and would break into dots. `thicker` in `look/bent_car.wesl` pushes them out along their normals until they fill about one, by 4 mm at most. The joint is a dark line of its own in the model, with its normals across it. Trim that's thin also spreads its glints from further away (`TRIM`), and drops of rain narrower than two pixels aren't drawn.

**A car its maker painted.** `?car=howl` is the Iron Howl, a worn pickup by dark_igorek. Its rust and scratches are pictures, so it has coordinates in its meshes and two sheets beside them: colour (`howl.webp`), and how open, rough and metallic it is (`howl_orm.webp`). `tools/painted.py MODEL.glb NAME` packs it, and any other car by the same maker. Its doors and its bonnet open and come off like the Ironvale's (`howl.rs`); its tail is one piece. `?car=racer` is the car for the race track, by toddeppe, made in the same way with `tools/racer.py`, which also paints over the real names on it. Both have their own two materials, `Paints::yours`, and their rear wheels are others than its front ones. Nothing opens on it so far.

For another car: its own short script beside that one, an entry in `Which` and its `Stance` in `game/src/car_body/model.rs`, its name in `CARS` in `web/quality.js`, its `Seat` in `seat.rs` (eyes, feet, steering wheel), and, if it opens, its hinges as in `ironvale.rs`. Only models with a free licence, CC0, CC-BY or MIT, and no real makes. By tidy-pepper-76.

## Parts of the coupe's body

`crates/coach` is a small kit for car bodies, and knows nothing of the game or the engine:

- `Outline`: the shape of a part, drawn flat, with round corners.
- `cut`: cuts that shape out of a surface, or a hole for it, and folds the edge over. The surface is a formula that says where each point is, so the light runs on unbroken from one part to the next.
- `Hinge`: where a part turns, how far, how much bending its latch bears, and how much tears it off.

How strong the doors are: `springs` and `tears` in `hinge`, in the file below. To look at it: `--at 300 --crash car --after 5`, and with `--harder 2` it hits that car twice as fast.

Your car is its first user. What opens on it is listed in `game/src/car_body/panels.rs`. `doors.rs` beside it cuts the right door out of the skin and the cabin, and the left one is its mirror image; `lids.rs` cuts the bonnet and the boot lid. For another part, begin with one of those two and add it to the list. What lies under the lids is in `bays.rs`, and the lamps and the grille are in `nose.rs`. While nothing is open, the whole car is still one mesh for each material: a part is drawn by itself only from the moment it moves.

A car's shadow comes from a simple copy of it that only the sun sees (`shadow` in `game/src/car_body/simple.rs`), so a fine part is drawn once in a frame, not twice.

To see the doors open: `--open 0,1,0,0` (left door, right door, bonnet, boot lid) with the picture command. The kit is by tidy-pepper-76; what comes next is in [#207](https://github.com/long-detour/game/issues/207).

## The cabin

Everything inside your car is in `game/src/car_body/cabin.rs` and the folder beside it, all made in code:

- `seats.rs`: a `Pad` is one cushion. Give it a line to follow, a width, a thickness and a number of pleats, and it sews itself. The seats, their headrests and the bench are ten of them.
- `dash.rs`: the dashboard, the dials, the radio, the column, the pedals and the mirror.
- `card.rs`: what a door has on its inner side.
- `light.rs`: how much daylight gets where. It comes in only at the windows, so each corner looks for them once, when the car is built, and keeps the answer in its colour.

Its sizes come from whoever sits in it (`Place::coupe` in `game/src/drivers.rs`): the knees are at z = -0.37 and the ankles at z = -0.76. Move the driver, and the pedals and the seat have to follow. The steering wheel turns by itself in `seat.rs`. The other cars have the same cabin with far fewer corners, as one only sees it through their glass.

To look at it: `--open 0,1,0,0 --orbit 75,16,2.6` from beside the car. By mighty-raven-66.

**There's no view from the driver's seat.** There was one until January 2027, and the insides weren't good enough beside the rest of the game. It may come back with an inside that holds up next to the outside: `git log -S'View::Seat'` finds what it was made of.

## What it's made of

A part says its material together with its colour: `s.colour = rubber(0x101011)`. There are `rubber`, `cloth`, `plastic`, `leather`, `carpet` and `steel`, and `hex` for anything smooth and dull. What each looks like is in `game/src/look/stuff.wesl`; for a new one, add a word in `game/src/car_body/shape.rs` and its look there. The patterns have no pictures to load: they're worked out from where a point is on the car, and fade before a thread or a grain gets smaller than a pixel, so nothing flickers from further away.

The paint has small metal flakes that catch the sun one by one, and its colour gets deeper towards the edges.

In the rain, beads of water sit on the paint where it faces up, and run down where it's steep (`game/src/look/beads.wesl`, by tidy-pepper-76). To treat the two differently is an idea from ["Dripping Rain"](https://www.alanzucconi.com/2018/08/10/shader-showcase-saturday-5/). They're only a bend in the clear coat, which then mirrors the sky in each of them, and they fade before they get smaller than a pixel.

The materials are by silver-cocoa-53.
