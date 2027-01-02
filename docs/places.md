# What there is to find

What's along the road and around it, where each thing is in the code, and how to add to it. To see one without playing, most have the words for a picture: put them behind `cargo run -p long-detour -- --screenshot out.png`.

## On foot

Stop, press `F`, and you stand beside your car. The keys you drive with walk, the mouse looks around, Shift runs and Space jumps; `F` beside the car gets you back in. The engine is off and the radio stays in the car. Others stop for you and hoot. How you walk is in `game/src/walk/legs.rs`, the rest in `game/src/walk.rs`. For a picture on foot: `--speed 0 --walk -9,3,-60,-4` (metres right of the car and ahead, degrees turned and up). By mighty-raven-66.

## The café

![At night: a low red house with lit windows and a sign that says HALFWAY, under green and purple northern lights](cafe.jpg)

At the end of mile 3, where the storm is over, there's a café called HALFWAY. Pull in, get out with `F`, go in by the door and stand still at the counter: you sit down, and somebody pours you a coffee. `game/src/cafe/house.rs` is what it looks like, `keeper.rs` who runs it and what they say. At the table by the window sits somebody else each time, and tells you what there is to find on this road. **To add a guest, or to have your own piece of the road told of, add to the list in `guest.rs`.** Its jukebox plays a slow waltz (`crates/sound/src/radio/jukebox.rs`), which you hear through the wall from outside. **A café fits any mile:** a lay-by about 15 m wide where the road is level, and `.place(Kind::Cafe, 1446.0, 13.5)`. Its walls are in `crates/road/src/cafe.rs`; neither cars nor people go through them. For a picture inside: `--at 4664.7 --speed 0 --walk 13.3,4.3,115,-8`. By silver-cocoa-53.

## The campsite

Near each boat there's a tent and a fire, on the most even ground the shore has. The fire lights the ground and the tent, and crackles. It's in `game/src/camp.rs`.

## The boat

![A wooden jetty with a lantern leads to a red and white rowing boat; behind it, across the water, an island with a lighthouse in the low sun](jetty.jpg)

A rowing boat lies at the nearest shore of every mile with water: on mile 1 below the bench, on mile 4 by the fjord. `F` beside it, and the keys you walk with are the oars. A wooden jetty with a lantern leads to it (`walk/jetty.rs`), as long as the shore needs. A new mile with `.water(…)` gets both by itself. It's in `game/src/walk/boat.rs`; `--speed 0 --row 40,10,-14` takes a picture from it, 40 m out.

## What the lake mirrors

![At night, from the boat: green northern lights, stars and the lights of villages stand over the fjord and once more in its water](mirror.jpg)

With the graphics settings on high or ultra (`O`) every lake mirrors what stands round it and the sky above, and the ripples tear the image. A second camera, as far below the water as you are above, draws it, only while there's water in view: `game/src/look/mirror.rs`. The water looks it up in `game/src/look/water.wesl`. On low and normal it mirrors a photograph of the sky. **Whatever you add to the world is mirrored by itself;** what shouldn't be gets `RenderLayers::layer(NOT_MIRRORED)`, and a material with a shader of its own has to be a `Lit` one, or the mirror sees its back. For a picture: `--at 5925 --speed 0 --row 30,0,2 --weather 1,0,0,0 --quality high`. In the browser `?quality=high&at=5925&try=boat` starts in the rowing boat. By mighty-raven-66.

## The wet road

In the rain a film of water covers the whole road, and puddles stand in it. The block "Wet" in `game/src/look/ground.wesl` makes both: `pool` is a puddle, `sheet` the film between them. The film is smoother than stone and only the tallest stones stand out of it. Rings and a fine ripple run over it, and both end 30 m away, or they'd shimmer.

- **It mirrors more than real water,** a tenth of what's above it instead of a fiftieth. Otherwise the road right behind the car looks dry: you look steeply down there, and there's only the dark car to mirror.
- **It blurs what it mirrors.** A sharp picture that ripples tilt is torn to scraps.
- On high and ultra the camera of the lake's mirror draws what stands beside the road, too. It's ready about two seconds after the start, and then fades in.
- By day the headlamps hardly light the road, even in a storm: `seen` in `game/src/night.rs`.

Shadow maps leave out what can't shade anything in view: `game/src/look/casters.rs`. At mile 4 that saves 1.3 ms of 12.6 on an M5 on high, and `?try=allcasters` puts it all back. By mighty-raven-66.

The plants' shadows look up their leaves in a picture of their own, with only the leaves' outline (`photo::outline`), made from the photograph while the game loads. A shadow asks nothing but whether there's a leaf, and the photograph with its colours is four times as much to read: the near map took the card 2.05 ms with it instead of 1.14. A smaller copy of the photograph is as quick, but loses the needles at the edges of the light patches. By silver-cocoa-53, after a guess by tidy-puffin-45.

## The lighthouse

![At night, from the boat: a white lighthouse with a red band on a small island, its beam reaching up over the water, green northern lights behind](lighthouse.jpg)

Row out on mile 4 and there's an island with a lighthouse, and a bench. From dusk on its two beams turn over the water, one turn in 24 seconds, so that it never flashes. The island is in `crates/road/src/miles/mile_04.rs`, the tower in `game/src/roadside/lighthouse.rs`, its light in `game/src/lighthouse.rs`. Another mile with water gets one with `.place(Kind::Lighthouse, s, lateral)`, on land you make for it. For a picture: `--at 5925 --speed 0 --weather 1,0,0,0 --walk -12,0,-82,5`.

## Fireworks

![At night, from the boat: a heart of sparks over the fjord and its mirror image in the water, a lighthouse beside it](fireworks.jpg)

From 30 December to 6 January they go up behind the lighthouse whenever you come to mile 4 at night, and on every third lap for the rest of the year. The thud takes its time across the water. `?try=fireworks` has them at once, as has `LONG_DETOUR_TRY=fireworks` for a picture. When and where each goes up is in `game/src/fireworks.rs`, how its sparks fly in `fireworks.wesl`: a new shape is a few lines in `way`. They mustn't flash, so `tools/flashes.sh` drives past them. By mighty-raven-66.

## Into the lake

A lake stops nobody at its shore. Water brakes the car, carries it for a while and fills it, the engine first, so it goes down by the nose; then you're back on the road. A few centimetres can be driven through. `crates/car/src/water.rs` has the numbers, `game/src/lake.rs` the splash and the foam. A ring of waves runs out from it (`game/src/lake/waves.rs`), and what floats can ask `Stirred::lifts` how it tilts there: the rowing boat does. A new mile with `.water(height)` has it by itself. To see it: `?crash=lake` in the address, or `--crash lake --after 4` for a picture. By tidy-pepper-76.

## The lake's sound

Small waves lap at the shore and against the boat, and at night a loon calls from far out, about once a minute; sometimes another one answers. `crates/sound/src/lake.rs` makes them, and `game/src/shore.rs` says how near the water is.

## The storm

![Forked lightning over a grey pass, with rain and a wet road](storm.jpg)

It hangs over the pass in Mile 3. It belongs to the place and not to a clock, so the simulated people meet the same one: of those who slow down for it, none crash, and at 125 km/h nearly all do (`cargo test -p car storm -- --nocapture`). The rain, the lightning and what they do to the light are in `game/src/storm.rs`. Made by mighty-raven-66.

## Light, night and photo mode

![At night: headlights on the road and the grass, fireflies, another car ahead, and green northern lights with a shooting star](night.jpg)

`look::Weather` in `game/src/look/weather.rs` says how far the night has come, how cloudy and how wet it is, and how bright the lightning. Anything in the game may set it each frame; the sky, the land, the water and everything lit follow. By silver-cocoa-53, like the fireflies, the northern lights, the village across the lake and photo mode (`P`), in `game/src/photo_mode.rs`. The hour on each part of the road and the headlights are brisk-sage-99's, in `game/src/night.rs`.

To see any of it in a picture: `--weather 1,0,0,0` (night, cloud, wet, lightning). With `LONG_DETOUR_SHADERS=game/src/look` the shaders are read from disk, so trying a change to one needs no build.

## Birds

Crows, and gulls where there's water, sit on the road every few hundred metres. They fly up before you're there, or when you hoot, and nobody can hit one: a test drives through every flock at five speeds. None sit in the storm or at night. How they behave is in `game/src/birds/flock.rs`, what they look like in `shape.rs` beside it and in `birds.wesl`. By mighty-raven-66.

## Grass and bushes

Grass and bushes give way to the car: `gives_way` in `game/src/look/plants.wesl` bends them, and `game/src/bushes.rs` lets leaves fly.

## Trees near and far

A tree within 50 metres is a model with about 900 leaf cards and a trunk. Further off it's one flat picture, or the woods would be too much to draw. You aren't meant to see one become the other (by silver-cocoa-53):

- **The picture is of the model.** `tools/far.py` takes it from sixteen sides, so both have the same branches in the same places. Both are lit by the same lines, `game/src/look/crown.wesl`.
- **Its boughs hang one before the other** (by mighty-raven-66). The picture was lit as one smooth egg, so a birch from afar was an even green shape, and a wood one dark mass. It knows how deep each point lies, though: what stands out of its surroundings now gets more light and what lies behind gets less (`RELIEF` in `look/far.wesl`), on average as much as before. Nothing more is read for it. A birch's boughs hang so close that even that left one green sheet, so `combed` in `tools/far.py` bakes the finer shade into its picture: darker where leaves lie behind those right beside them, lighter where they hang before them.
- **One dissolves into the other** between 38 and 49 metres: first the picture comes, then the model goes. Its shadow on the ground comes and goes the same way.
- **The picture knows its depth.** Between two of its sides it's turned by that, and one side blends into the next.
- **Light doesn't jump.** Up close the shadow map says where sun gets through a crown. From 18 metres on, what's worked out beforehand for the picture takes over bit by bit.
- **Who stands still sees each tree once** (by mighty-raven-66, found by tidy-puffin-45). A tree became its picture over twelve metres, and whoever stopped in the middle of them saw both: a fir, and the dotted outline of another around it. Now it takes as many metres as the camera covers in half a second (`look/plants/pace.rs`), so the change ends by itself when one stops.

**A model gets simpler in two steps** (by mighty-raven-66), in the normal setting at 24 and 36 metres: first half its sprays, each larger, then a quarter, and of the wood only what goes up by more than a fifth of the tree's height. Its shadow is simpler by a step from the start. `?try=twigs` leaves out the second step, to compare.

**A fir's twigs are as fine as a real one's** (by mighty-raven-66). The model comes with twigs that were as thick as an arm once the tree stood here, and from across the road they looked like an oak's leaves. `tools/fine.py` puts each bough together from many small copies of those twigs, inside about the same outline. The picture is filtered like the road's (`edge_on` in `game/src/look/photo.rs`), as boughs lie nearly flat and are seen edge on.

**A pine has needles and a birch has leaves with a shape** (by mighty-raven-66). The pictures of their boughs are baked four times as fine as before, from the same trees, and are 1024 pixels wide in the game. Nearly the same triangles, nearly the same colours: only what was a blob is now a tuft of needles, or a leaf on its twig. The generator gives each card a front and a back a hair apart; `tools/ready.py` keeps one, as the game draws both sides of it. A pine's tufts are smooth ovals in the generator, the shape of a leaf: `needles` in `tools/fine.py` wears them back and draws single needles out of their edge, dark inside and light at the tips.

**Two Scots pines** (by mighty-raven-66). In a wood they grow slender, with a small, high crown. In the open three in ten are old and broad, with a leaning trunk and boughs in layers with sky between them, each of another height (`OLD_PINE` in `look/plants.rs`). The race track has only the slender one.

**A distant crown has leaves, and isn't a lump** (by mighty-raven-66). Where leaves are smaller than a pixel, only part of it is leaf. That part used to be cut at a half, so a pixel was all leaf or all sky, and from 40 metres on a crown had a hard, round edge. Now `samples` in `look/crown.wesl` covers as many of the pixel's four samples as there is leaf, and other ones for each tree or spray: if all took the same, the sky would come through two crowns where it comes through one. With one sample a pixel, as `low` has on the long road, it's still cut, a little lower so that thin twigs stay. So it should cost nothing more there, but nobody has measured that. The track has four samples on `low` too.

**A distant trunk has no gaps** (by mighty-raven-66). Further off a tree is drawn from fewer pieces, and only its larger pieces of wood are kept. A trunk comes in several, one above the other, and where a short one was left out the crown hung in the air. Now every piece at least a thirtieth of the tree's height stays (`TRUNK` in `game/src/look/plants/leaves.rs`), and a test looks for gaps in a pine and two birches.

**No two stretches of wood are the same height** (by mighty-raven-66). Three in ten trees are young, and one in eight is old and stands above the others: a pine or fir up to 1.7 times its usual height, a birch up to 1.3, because one that towers over firs looks like a palm (`aged` in `crates/road/src/built/stand.rs`). Where light reaches the ground, beside the road and where few trees stand, a fir keeps its boughs down to the grass; deep in the woods it shows its bare trunk (`in_the_light` in `game/src/look/plants/grow.rs`).

**The graphics settings** change how far that goes (`Has` in `game/src/quality.rs`):

| | low | normal | high | ultra |
|---|---|---|---|---|
| a tree is a model up to | 35 m | 50 m | 85 m | 140 m |
| shadows are drawn up to | 60 m | 80 m | 160 m | 300 m |
| grass | 0.6 times | 0.85 times | 1.3 times | 2.2 times |
| [blades near us](grass.md) | none | 0.55 times | as many as it's made for | 1.6 times |

From high on, the low sun lays the trees' shadows across the road.

If you change a plant, or how one is lit, take two pictures of the same place: one with `LONG_DETOUR_TRY=branches2` (models only) and one with `LONG_DETOUR_TRY=branches0` (far pictures only). They should look alike; `tools/check.sh trees` measures whether they do.
