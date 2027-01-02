# Where the pictures come from

The code is under the MIT licence. Everything here is public domain (CC0), except what is said to be otherwise below. There are no recordings: every sound is worked out from numbers.

The engines' loops (`crates/sound/revs`) were written by [engine-sim](https://github.com/ange-yaghi/engine-sim) by AngeTheGreat (Ange Yaghi), MIT: two of the engines that come with it, and the echo of an exhaust from its sound library. It runs without its window thanks to the renderer in [tesla-pi](https://github.com/elwinchia/tesla-pi) by elwinchia, BSD 3-Clause. Neither program is in this repository; `tools/revs` fetches them.

From Poly Haven (CC0), reworked with the scripts in `tools/` into `game/assets/`:

- Sky, and the light it gives: [Rocky Ridge (Pure Sky)](https://polyhaven.com/a/rocky_ridge_puresky).
- An overcast day's sky, the race track's, and its light: [Overcast Soil (Pure Sky)](https://polyhaven.com/a/overcast_soil_puresky), by `tools/grey_sky.py`.
- Road and land: [Asphalt Pit Lane](https://polyhaven.com/a/asphalt_pit_lane), [Asphalt 02](https://polyhaven.com/a/asphalt_02), [Withered Grass](https://polyhaven.com/a/withered_grass), [Grass Path 2](https://polyhaven.com/a/grass_path_2), [Rock Face 03](https://polyhaven.com/a/rock_face_03), [Forrest Ground 01](https://polyhaven.com/a/forrest_ground_01), on the race track [Asphalt Track](https://polyhaven.com/a/asphalt_track). Trunks: [Pine Bark](https://polyhaven.com/a/pine_bark).
- What people have built: [Rough Wood](https://polyhaven.com/a/rough_wood), [Rock Wall 10](https://polyhaven.com/a/rock_wall_10), [Rusty Metal 02](https://polyhaven.com/a/rusty_metal_02), [Rusty Metal Sheet](https://polyhaven.com/a/rusty_metal_sheet), [Barrel 03](https://polyhaven.com/a/barrel_03), [Old Tyre](https://polyhaven.com/a/old_tyre).
- Plants: [Pine Tree 01](https://polyhaven.com/a/pine_tree_01), [Searsia Lucida](https://polyhaven.com/a/searsia_lucida), [Wild Rooibos Bush](https://polyhaven.com/a/wild_rooibos_bush), [Grass Medium 01](https://polyhaven.com/a/grass_medium_01) and [02](https://polyhaven.com/a/grass_medium_02), [Fir Sapling Medium](https://polyhaven.com/a/fir_sapling_medium).
- Beside the road: [Rock Moss Set 01](https://polyhaven.com/a/rock_moss_set_01), [Rock 09](https://polyhaven.com/a/rock_09), [Namaqualand Boulder 04](https://polyhaven.com/a/namaqualand_boulder_04), [Dead Tree Trunk 02](https://polyhaven.com/a/dead_tree_trunk_02), [Dead Tree Trunk](https://polyhaven.com/a/dead_tree_trunk), [Tree Stump 01](https://polyhaven.com/a/tree_stump_01), [Dry Branches Medium 01](https://polyhaven.com/a/dry_branches_medium_01), [Fern 02](https://polyhaven.com/a/fern_02), [Shrub 03](https://polyhaven.com/a/shrub_03).
- The flowers and weeds beside the road (`game/assets/verge`): grown with [webgpu-biome](https://github.com/jakobholmelund/webgpu-biome) by Jakob Holmelund, whose code is MIT. Their pictures of leaves and flowers are CC0 and **AI-generated**, as its author says. `plantGlb(species, { seed, day })` with seed 1 (and 2), on the day of the year each looks best: cow parsley 160, lupin 165, oxeye daisy 170, stinging nettle 190, meadowsweet 195, yarrow 200, fireweed and spear thistle 205, broad dock 210, goldenrod 235. Those under the trees likewise: foxglove 172, lady fern 180, bilberry and bracken 200, heather 232. `tools/verge.py` packs them all. Each leaf came with a front and a back a hair apart; `tools/single.py` takes the backs out, as the game draws both sides of every leaf.

By other artists, licensed [CC-BY 4.0](https://creativecommons.org/licenses/by/4.0/), made smaller by `tools/landmark.py`, with the shade put into the colour:

- [Red Barn](https://sketchfab.com/3d-models/red-barn-906b74a1b8d7443eb66545dcc8a1b1c7) by volvor, without its decorations.

## Your car

**CarConcept**, © 2024 Darmstadt Graphics Group GmbH, model and textures by Eric Chadwick, licensed [CC-BY 4.0](https://creativecommons.org/licenses/by/4.0/), from [Khronos' glTF Sample Assets](https://github.com/KhronosGroup/glTF-Sample-Assets/tree/main/Models/CarConcept). It's based on [Free Concept Car 004](https://sketchfab.com/3d-models/free-concept-car-004-public-domain-cc0-4cba124633eb494eadc3bb0c4660ad7e) by Unity Fan, public domain (CC0).

Changed: `tools/car.py` scaled it, left out the number plate, the emblem on the steering wheel and all of its textures (so none of Khronos' logos are in the game), took away about half of its triangles, and kept its painted shade as a number in each corner. The colours are ours.

**Ironvale GT 1969 - Muscle Coupe (Game-Ready)** by [TimBorozdin](https://sketchfab.com/3d-models/ironvale-gt-1969-muscle-coupe-game-ready-0972a5201ec442488b154b883cf88aa8), licensed [CC-BY 4.0](https://creativecommons.org/licenses/by/4.0/).

Changed: `tools/ironvale.py` made it smaller (to 2.55 m between the axles), left out what nobody sees with everything shut, gave it fewer triangles, and took its colours and shade from its pictures into the corners. The bonnet has a new, smoother surface, and the doors and the bonnet have a dark line round them. The chrome behind the number plate lies 3 mm further in. Its paint is ours.

**IRON HOWL V8** by [dark_igorek](https://sketchfab.com/3d-models/iron-howl-v8-47a361137a3749858d21b2ce8bcbe21e), licensed [CC-BY 4.0](https://creativecommons.org/licenses/by/4.0/).

Changed: `tools/painted.py` scaled it (to 2.55 m between the axles), left out what nobody sees, gave it fewer triangles, and put its pictures, smaller, on two sheets. Its normal maps are left out.

**Race Car 01** by [toddeppe](https://sketchfab.com/3d-models/race-car-01-7243b4952d4341ff96d2c5a9ff431238), licensed [CC-BY 4.0](https://creativecommons.org/licenses/by/4.0/).

Changed: `tools/racer.py` scaled it (to 2.55 m between the axles), left out what nobody sees, gave it fewer triangles, and put its pictures on two sheets. The names of a real race and a tyre maker are painted over, and its green paint is our dark blue. Its normal maps are left out.

## The pines and the birches

Grown with [webgpu-trees](https://github.com/jakobholmelund/webgpu-biome) by Jakob Holmelund (MIT). The slender Scots pine is 21 m tall, its crown 3.6 m to each side and starting at 12 m; the old, broad one is 18 m tall, its crown 5.6 m to each side and starting at 10 m (`seed` 44), and `tools/pines.py` turns the sharp bend in its trunk into one long curve, opens gaps in its crown and ends its boughs in tufts; the silver birches are 15 and 16 m tall, their crowns about 4.5 m to each side, starting at 4 and 5 m. The tool's own birch recipe (`dna`) hangs like a willow, so ours has a shorter curtain (`curtainLength` 0.6 and 0.9 in place of 1.38) and a stronger leading shoot (`apicalDominance` 0.78, `juvenileApical` 0.92, `sympodialRate` 0.25, `reiterationRate` 0.1): one sees single boughs, and sky between them. The tool leaves the thin boughs at the top out of its light models, and puts a few large, flat sprays there: `tools/twigs.py` grows the boughs again and hangs single feathery twigs from them, cut from the same picture (`FEATHERS` says where each one is). The broad pine loses its loose tufts there (`joined`). Their pictures are CC0. **Those of the needles, the leaves, the pine's upper bark and the birches' bark are AI-generated**, as their author says in [SOURCES.md](https://github.com/jakobholmelund/webgpu-biome/blob/main/packages/trees/assets/SOURCES.md); the pine's lower bark is [Pine Bark](https://polyhaven.com/a/pine_bark) by Dimitrios Savva. `tools/ready.py` took each tree's lightest model but one. Their boughs were baked at 2048 pixels (`export-glb.mjs PACK --shape N --texture 4096 --triangles 12000,3200,1750` for the slender pine, `12000,5000,3000` for the broad one, `12000,4500,2800` for the birches); at the usual 512 a birch leaf is three pixels wide. The single needles at the edge of the pine's tufts are drawn by `tools/fine.py`, in the tufts' own colours.

Growing them needs something that reads the transparency in AVIF pictures. ffmpeg 5 doesn't and says nothing: the trees then have dark rags between their leaves.

## The firs and the bushes

**Realistic fir trees pack (LODS, gameready)** by LOLIPOP (lolipop_1707), licensed [CC-BY 4.0](https://creativecommons.org/licenses/by/4.0/), from [Sketchfab](https://sketchfab.com/3d-models/realistic-fir-trees-pack-lods-gameready-f58e8b6d733e4b0586e5b7db847b89e7).

**Bush models pack (gameready, LODs)** by LOLIPOP (lolipop_1707), licensed [CC-BY 4.0](https://creativecommons.org/licenses/by/4.0/), from [Sketchfab](https://sketchfab.com/3d-models/none-f2d9ffd3e6a94cf0b9464ccd66a4c2f8).

Changed: `tools/ready.py` took three of the firs and one of the bushes, with fewer triangles, made the leaves' pictures smaller, kept the bark's colour in the corners, and took pictures of them for far away.

The firs' boughs are made anew from small copies of the pack's own twigs (`tools/fine.py`), as on trees this tall its twigs were as thick as an arm. After that `tools/combs.py` grew every spray again from the picture's single twig: side twigs next to each other and swept forward, as a spruce has them. Small copies of whole boughs had run into each other, and against the sky that looked like a net.

## What stands round the race track

**Realistic Race Track - Rowan Park** by [RCC Design](https://sketchfab.com/3d-models/realistic-race-track-rowan-park-434c19500bb5463bb87a67d4986ecaa3), licensed [CC-BY 4.0](https://creativecommons.org/licenses/by/4.0/): the lorries, motorhomes, tent, marshals' towers and light masts, and the picture of the guard rail.

Changed: `tools/paddock.py` took seven of its models, made their pictures smaller and painted over a maker's sign on the motorhomes. `tools/built.py` cut the rail's picture down to its more worn half and took its colour out.

The stand, the pits, the fences, the start's gantry and the walls are built in code (`game/src/track/`). Their surfaces are photographs from Poly Haven, CC0, with the colour taken out by `tools/built.py`: [Concrete Wall 008](https://polyhaven.com/a/concrete_wall_008), [Blue Metal Plate](https://polyhaven.com/a/blue_metal_plate), [Box Profile Metal Sheet](https://polyhaven.com/a/box_profile_metal_sheet), [Painted Metal Shutter](https://polyhaven.com/a/painted_metal_shutter). The names on the boards are made up, and drawn by the same script.

## The race track's line and land

These are measurements, not pictures, and lie in `crates/road/lap/`.

The line and the width of the lap are from [TUMFTM/racetrack-database](https://github.com/TUMFTM/racetrack-database), made by the Chair of Automotive Technology of the Technical University of Munich from satellite pictures and [OpenStreetMap](https://www.openstreetmap.org/copyright), © OpenStreetMap contributors. The file is unchanged, under the LGPL-3.0, which lies beside it and covers it alone.

How high the land is there comes from EU-DEM, produced with funding by the European Union (Copernicus programme), read by `tools/lap-heights.py` through [opentopodata.org](https://www.opentopodata.org).
