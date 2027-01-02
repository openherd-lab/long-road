# What stands round the race track

By mighty-raven-66. `?place=track` in the address, or `LONG_DETOUR_PLACE=track` outside the browser, starts the game there. The code is in `game/src/track/`.

- **Where things stand** is a list of rows in `place.rs`: what, from which metre of the lap to which, and how far from its middle. `around.rs` adds the rows for the rest of the lap: a rail or a wall wherever the car is stopped by one, tyres outside sharp bends, terraces of seats to watch bends from, and now and then boards, a camp or a marshals' tower.
- **The pieces** are built in code, a bay of 8 m or a length of 5 m at a time: `pieces.rs`, `pits.rs`, `stand.rs`. The lorries, motorhomes and masts are models (`models.rs`).
- **On the start straight** there's more by itself: lamps on an arm and cloths on the fence (`signs.rs`), the stand across its far end (`across.rs`), and balloons over the whole lap (`balloon.rs`). The far stand is set down straight, as one that followed the tight bend would be stretched.
- **The big stand** has seven rows of seats over a wall of panels, and pale girders under its roof. The garages end 144 m after the start line, so that one sees the round pit tower behind them from there. The people are in `people.rs`.
- **Behind the big stand** (`behind.rs`) are ways in, kiosks, stairs and a yard to park in, with its gate level with the start line. The side road from the long road ends there. Where its walls and its parked cars are says `crates/road/src/lap/yard.rs`; `parked.rs` puts the cars there, in the simple shapes of the others' cars, so they look rough from very near.
- **The rail** stands where `Lap::barrier` in `crates/road/src/lap/walls.rs` says, which is also what stops the car: 14.5 m past the asphalt on straights, if there's room, and 26.5 m behind gravel. It never jumps sideways, a test holds that. What stands behind it goes by it: fences, terraces, woods.
- **To draw them costs little:** 120 m of track are one mesh with one material (`surface.rs`, `built.wesl`), and the wire nets a second one.
- **How dark it is under a roof** is worked out once, as they're put up (`light.rs`). Across the track, each thing is a few boxes. From every corner 72 lines go to the sky, and some are stopped. What's left is kept in the corner's colour, and holds at noon as at dusk. A new piece with a roof needs its boxes in `blockers`, or it's too light under it.
- **The banks** of grass behind the rails are part of the land: `crates/road/src/lap/banks.rs` lists where, how high, and whether trees grow there. They only fit where no other part of the lap is near, and a test says so. The bare one has a small stand on top.
- **The lawns** have real blades within 30 m, the long road's (`look/blades.wesl`), cut to 5 to 12 cm (by mighty-raven-66). `lawn` in `look/blades/soil.rs` says where they grow: not on the asphalt, the kerbs, the stones behind them or the gravel. They take the colours that `mown` in `track.wesl` paints the ground with, in the same patches, so one doesn't see where they end.
- **The woods** are in `look/plants/lap.rs`: birches in two shapes, with firs among them in patches, higher here and lower there by groups and each by itself (all of one height, they were a hedge), 120 m deep behind the fence. Bushes between the trunks close them to the ground, and only low things grow at their ragged edges: from afar a tall tree by itself is a crown in the air, its trunk too thin to be seen. Behind the yard of the stand, where the side road comes up, the wood is a wild one instead: pines, firs and a few birches in groups, with the stand between them (by mighty-raven-66).

## The side road up to it

The track lies in the same land as the long road, and a side road goes from one to the other (by brisk-sage-99, `crates/road/src/side.rs`). `?try=alone` in the address has each place by itself, as it was before, to compare. Round that road, by mighty-raven-66:

- **The road itself** is drawn in strips like the long road's, in `look/slab/side.rs`. At its mouth it lies 4 cm over the long road's verge, and its edges go down into it.
- **Two brown signs** say where it leaves: one 200 m before, and a pointer across from its mouth. Where they stand is in `crates/road/src/side/signs.rs`, which also makes them solid. `roadside/turnoff.rs` draws them.
- **Its woods** (`crates/road/src/side/woods.rs`) stand in clumps with gaps, bushes and young firs in front, and are open at both ends, so that one sees the long road and the track from it. They are things of the miles they stand in, and so drawn, solid and loaded like every other tree. The track's own planted wood ends 92 m from its middle where these begin.
- **What grows below them,** ferns, flowers, dead branches and stones, is the same as along the long road. `look/along.rs` says by which roads it's laid out, a few metres at a time.
- **The miles come again, and the side road with them.** Whatever is counted along it is for the first round, and has to be moved by where the round begins.

To add something, write a function that gives a `Shape`, name it in `What`, and give it a row. The tests in `place.rs` say whether anything of it stands on the track.
