"""Zebra stripes on a car's paint, as body makers look at it: a car that mirrors even stripes in calm,
long lines has calm metal. Where they wobble, swirl or tear, so will the sky and the woods.

    python tools/car_steps.py --back game/assets/car/ironvale.bin RAW.bin
    python tools/zebra.py OUT.png RAW.bin [Ironvale_GT_1969.glb ...]

One row for each file: the front, the side and the back. Blue is the back of the sheet. A .glb is the
Ironvale as its artist made it; a raw .bin is what `car_steps.py` packs for the game."""
import struct
import sys

import numpy as np
from PIL import Image

# Where the paint is among a .bin's 29 meshes: the body, both doors, the bonnet, the boot.
PAINT, MESHES = (0, 9, 14, 19, 24), 29
# From where, what's in the middle, and how wide the picture is, metres.
VIEWS = [((-0.55, 0.45, -1), (0, 0.65, -1.1), 2.3), ((-1, 0.28, 0.12), (0, 0.6, 0), 4.6), ((0.6, 0.6, 1), (0, 0.65, 1.3), 2.4)]
WIDE, HIGH = 820, 460


def made(path):
    import ironvale

    model = ironvale.Model(path)
    pictures = ironvale.Pictures(model)
    for part in model.parts:
        if part["material"]["name"] != "MI_IV_Body_LOD0" or part["path"].endswith("_Inner"):
            continue
        coat = pictures.at(part["material"]["name"], part["uv"][part["faces"]].mean(1))[2][:, 0]
        if (coat > 128).any():
            yield *ironvale.placed(part, False), part["faces"][coat > 128]


def packed(path):
    data, here = open(path, "rb").read(), 0
    for mesh in range(MESHES):
        corners, indices, looks, *box = struct.unpack_from("<3I6f", data, here)
        here += 36 + looks * 16
        at = np.frombuffer(data, "<u2", corners * 3, here).reshape(-1, 3) / 65535 * box[3:] + box[:3]
        normals = np.frombuffer(data, "<i2", corners * 3, here + corners * 6).reshape(-1, 3) / 32767
        here += corners * 14
        if mesh in PAINT:
            yield at, normals, np.frombuffer(data, "<u4", indices, here).reshape(-1, 3).astype(int)
        here += indices * 4


def unit(of):
    return of / np.linalg.norm(of, axis=-1, keepdims=True).clip(1e-9)


def spots(at, normals, faces, back, pixel):
    """Places all over the sheet, a few to each pixel, and which way it faces there."""
    a, b, c = (at[faces[:, i]] for i in range(3))
    flat = np.abs(np.cross(b - a, c - a) @ back) / 2
    which = np.repeat(np.arange(len(faces)), np.ceil(flat / pixel**2 * 3.5 + 1).astype(int))
    u, v = np.random.default_rng(1).random((2, len(which)))
    u, v = np.where(u + v > 1, 1 - u, u), np.where(u + v > 1, 1 - v, v)
    shares = np.column_stack([1 - u - v, u, v])
    return tuple(np.einsum("nk,nkd->nd", shares, of[faces[which]]) for of in (at, normals))


def stripes(parts, eye, middle, size):
    back = unit(np.array(eye, float))
    right = unit(np.cross([0, 1, 0], back))
    up, pixel = np.cross(back, right), size / WIDE
    nearest, picture = np.full(WIDE * HIGH, -9.0), np.full((WIDE * HIGH, 3), 60, np.uint8)
    for part in parts:
        at, normals = spots(*part, back, pixel)
        at, normals = at - middle, unit(normals)
        x, y = (at @ right / pixel + WIDE / 2).astype(int), (HIGH / 2 - at @ up / pixel).astype(int)
        far, facing = at @ back, normals @ back
        seen = np.flatnonzero((x >= 0) & (x < WIDE) & (y >= 0) & (y < HIGH))
        seen = seen[np.argsort(far[seen])]
        spot = y[seen] * WIDE + x[seen]
        front = far[seen] >= nearest[spot]
        seen, spot = seen[front], spot[front]
        mirrored = 2 * facing[seen] * normals[seen, 1] - back[1]
        band = (np.clip(np.sin(mirrored * 26) * 2 + 0.5, 0, 1) * 215 + 20).astype(np.uint8)
        nearest[spot] = far[seen]
        picture[spot] = np.column_stack([band, band, np.where(facing[seen] < 0, 255, band)])
    return picture.reshape(HIGH, WIDE, 3)


if __name__ == "__main__":
    rows = []
    for path in sys.argv[2:]:
        parts = list(made(path) if path.endswith(".glb") else packed(path))
        print(f"{path}: {sum(len(part[2]) for part in parts)} triangles of paint")
        rows.append(np.hstack([stripes(parts, *view) for view in VIEWS]))
    Image.fromarray(np.vstack(rows)).save(sys.argv[1])
