# Where the pictures in `game/assets` come from

They're made from Poly Haven's scans (CC0) with these scripts. Only needed to change them. In an empty folder `refs/dl`:

```sh
python3 tools/getgltf.py get pine_tree_01 fir_sapling_medium searsia_lucida wild_rooibos_bush grass_medium_01 grass_medium_02
python3 tools/gettex.py 2k asphalt_pit_lane asphalt_02 withered_grass grass_path_2 rock_face_03 forrest_ground_01
```

- `plant.py oak OUT` and so on: cuts a scanned tree of up to 7 million triangles down to about 2,000. The trunk is simplified; the leaves become crossed cards with photographs of the same tree's own twigs. For far away, `far.py` then takes pictures of this model from sixteen sides, with how far each point is towards us beside it. Name a file as well, and it shows scan and model next to each other: they should cover about as much of the sky.
  For firs, `sprays.py` lays a photographed spray of needles where each of the scan's twigs grew.
- `ready.py NAME PACK.glb OUT`: the same files from a tree that was already made for games.
  For the old pine, `pines.py` bends its trunk softly and opens its crown. For the firs, `combs.py PICTURE.webp OUT.webp` grows the boughs on their picture again, each twig beside the next; afterwards `far.py` and `relief.py` have to run anew.
- `steps.py RAW.bin OUT.bin`: the last step for each plant's model, a third as large to download. The game reads only these; `--back` makes a raw one again, for `far.py`.
- `car_steps.py RAW.bin OUT.bin`: the last step for each car's model, after `car.py`, `ironvale.py`, `painted.py` or `racer.py`. `--back` makes a raw one again, for `zebra.py`.
- `scan.py SCANS OUT`: packs rocks, ferns, turf and dead wood for the roadside where the trip begins (`game/src/look/scans.rs`).
- `grass.py OUT`: tufts from scanned blades, dried.
- `ground.py`: evens out brightness so that repeats don't show, and packs height and roughness.
- `sky.py SKY.hdr OUT`: raises the sun to 9 degrees, turns it to where the game has it, and works out the light the sky gives.

They need Python with numpy, scipy, opencv-python-headless, pillow and fast-simplification.

# Checking the shaders

`python3 tools/shaders.py` finds wrong names, types and imports in the ground's shaders in a few seconds, without building the game: for the long road, and for the race track as a browser and as a computer of one's own draw it.
