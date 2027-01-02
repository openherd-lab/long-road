# Grass

Within 30 m of the eye every blade of grass stands by itself; beyond that photographed tufts take over. By silver-cocoa-53.

**A tuft goes down as a whole** (by mighty-raven-66) when the car is over any part of it, and it thins out with distance as a whole. Each of its corners did that by itself before, and a tuft half under a wreck was cut from corner to corner, as if with a ruler. Its foot and width are in its normal (`mow.rs`), `pressed` in `look/crown.wesl` does the rest.

**On `low` each strand has a foot of its own** (by mighty-raven-66). With four samples a pixel a tuft fades where it meets the ground. With one nothing can fade, and each tuft ended in a straight line just above the earth, like a pane of glass. Now one strand begins a little higher than the next (`rooted` in `look/plants.wesl`), and is darker down there, as deep grass is.

**Blades** (`game/src/look/blades.rs`, `blades/tile.rs`, `blades.wesl`). Tiles of 2 by 2 m lie round the eye, and all of them have the same six meshes, one for each distance. What makes one place different from another is worked out in the vertex shader, from the ground under each blade: how tall it is, how dry, how much sun gets there. So nothing has to be made or sent while driving except the soil below.

- **Tufts.** Two blades in three belong to a tuft and lean outward from its middle. Tufts have a size and a colour of their own.
- **Seed heads** are small ears left and right on a stalk, a single leaf further off. They stand in drifts where the meadow is dry. Light comes through them, so they glow against a low sun.
- **Dark feet.** Little sky gets down between the blades, and a low sun finds only their upper ends. That's what gives the meadow its depth.
- **Distance.** Blades go one at a time, shrinking into the ground, and those that stay get wider. `standing` in the shader and `LEVELS` in Rust have to agree, which a test sees to.
- **The car** lays them flat, and the faster it went, the longer they take to rise. What stands beside it bows in the air it drags along (`draught` in `blades.wesl`).

**Between the tufts lies a mat** (by mighty-raven-66): last year's stalks, moss and short green (`matted` in `look/meadow.wesl`). The withered grass there was one even tan from above, and with a low sun on it that looked like sand. Now the same photograph is read a second time, turned and half as large, with dark gaps between its stalks, and the wood's moss grows through it in patches. Only up to 26 m away, as further off the tufts hide the ground. On `low` nothing more is read: the one photograph gets its gaps and its green painted on.

**Far off the ground is grass, too** (by mighty-raven-66). From a bank's foot to its top one sees no earth between the blades, but ours was bare and brown from 30 m on, with each tuft a block on it. Now it takes the colours of the tufts that stand there, dry and fresh in the same patches (`overgrown` in `look/meadow.wesl`; `withered` is `meadow` of `mow.rs`), less of it under trees. And a tuft is round and uneven at its foot, no longer cut off straight (`rooted` in `look/plants.wesl`). No photograph is read for it, and nothing more is drawn.

**The turf beside the race track has strands of its own** (by mighty-raven-66). `mown` in `look/track.wesl` paints it, and up close it was smooth, as the blades stand there. On `low` there are none, and between them one saw it on `normal` too. Now the height in the photograph of grass, which was read already, makes it dark between the strands and pale on top of them. It's taken from its mean, so that the turf is as light as it was.

**Ferns and tall flowers never hide your car** (by mighty-raven-66). Those between the camera and your car, up to 14 m away, are drawn lower than the line of sight (`below_sight` in `look/scans.wesl`): the camera at a crash and in the slow replay stands no higher than a fern.

**Soil** (`game/src/look/blades/soil.rs`). A square of 64 m round the eye, a number every half metre: height, how much grows, sun, dryness. It wraps round, so that as we go only the rows that come in are worked out.

**Tufts further off** (`game/src/look/plants/mow.rs`). Photographs on crossed cards, a stretch of road at a time. Where blades stand they step back, each at its own distance.

`Has::blades` in `game/src/quality.rs` says how many blades a setting has; low has none, only the tufts. `?try=noblades` shows what it looks like, and costs, without.

Learned from: [bevy-grass](https://github.com/GEMI/bevy-grass) (blades as curves, bent in the shader) and [webgpu-grass](https://github.com/jakobholmelund/webgpu-grass) (kinds of grass, and its pictures of what it should look like). The code is our own.
