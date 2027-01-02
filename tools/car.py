#!/usr/bin/env python3
"""Turns an artist's car (a .glb) into game/assets/car/*.bin: a few meshes, one for each of our
materials, in the car's own frame, with the shade the artist painted in kept in each corner.

    python3 tools/car.py CarConcept.glb RAW.bin
    python3 tools/car_steps.py RAW.bin game/assets/car/concept.bin

Needs numpy, scipy, Pillow and fast-simplification. What goes where is in MADE_OF, and the format is in car_body/model.rs."""
import io, json, struct
import sys
import fast_simplification
import numpy as np
from PIL import Image
from scipy.spatial import cKDTree
from car_tail import dress

# The model's own sizes: where its axles are along it, and how far its wheels are from the middle.
FRONT, REAR, RADIUS, SIDE = 1.486, -1.313, 0.384, 0.98
WHEELBASE = 2.55
SCALE = WHEELBASE / (FRONT - REAR)
# Names and emblems of somebody, which the licence leaves out.
LEFT_OUT = ("License Plate", "InteriorSteeringEmblem")

# Each of the model's materials: which of our meshes, its colour, and what it's made of (shape.rs).
RUBBER, CLOTH, PLASTIC, LEATHER, CARPET, STEEL, JOINT, TRIM = 1, 2, 3, 4, 5, 6, 7, 8
MADE_OF = {
    "Paint 1": ("paint", (1.0, 1.0, 1.0), 0),
    "Paint 2": ("paint", (0.10, 0.06, 0.06), 0),
    "Glass": ("glass", None, 0),
    "Headlight": ("lens", (1.0, 1.0, 1.0), 0),
    "Brakelight": ("bulbs", (1.0, 1.0, 1.0), 0),
    "Signallight": ("amber", (1.0, 1.0, 1.0), 0),
    "Rim2": ("chrome", (1.0, 1.0, 1.0), 0),
    "Mirror": ("chrome", (1.0, 1.0, 1.0), 0),
    "Rim1": ("matte", (0.02, 0.02, 0.022), 0),
    "Brake": ("matte", (0.50, 0.02, 0.01), 0),
    "Disc": ("matte", (0.45, 0.45, 0.45), STEEL),
    "Hardware": ("matte", (0.27, 0.27, 0.27), STEEL),
    "Mechanical": ("matte", (0.03, 0.03, 0.03), 0),
    "Tireside": ("matte", (0.012, 0.012, 0.012), RUBBER),
    "Tiretread": ("matte", (0.010, 0.010, 0.010), RUBBER),
    "Interior 1": ("matte", (0.012, 0.012, 0.012), PLASTIC),
    "Interior 2": ("matte", (0.014, 0.014, 0.014), LEATHER),
    "Interior 3": ("matte", (0.20, 0.06, 0.02), LEATHER),
    "Panel Sides": ("matte", (0.012, 0.012, 0.012), PLASTIC),
    "Floormat": ("matte", (0.010, 0.010, 0.010), CARPET),
    "Dashboard": ("matte", (0.010, 0.010, 0.010), PLASTIC),
    "black": ("matte", (0.008, 0.008, 0.008), 0),
}
MESHES = ["paint", "chrome", "matte", "glass", "lens", "bulbs", "amber", "tyre", "rim"]


class Model:
    """What's in a .glb: `parts` has each piece in the model's frame."""

    TYPES = {5121: np.uint8, 5123: np.uint16, 5125: np.uint32, 5126: np.float32}
    WIDE = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4}

    def __init__(self, path):
        data = open(path, "rb").read()
        size = struct.unpack("<I", data[12:16])[0]
        self.tree, self.data = json.loads(data[20 : 20 + size]), data[28 + size :]
        self.parts = []
        for root in self.tree["scenes"][0]["nodes"]:
            self.walk(root, np.eye(4), "")

    def numbers(self, which):
        of = self.tree["accessors"][which]
        view = self.tree["bufferViews"][of["bufferView"]]
        kind, wide = self.TYPES[of["componentType"]], self.WIDE[of["type"]]
        start = view.get("byteOffset", 0) + of.get("byteOffset", 0)
        step = view.get("byteStride", 0) or np.dtype(kind).itemsize * wide
        raw = np.lib.stride_tricks.as_strided(
            np.frombuffer(self.data, np.uint8, offset=start),
            (of["count"], np.dtype(kind).itemsize * wide), (step, 1))
        return raw.copy().view(kind).reshape(of["count"], wide)

    def picture(self, texture):
        image = self.tree["images"][self.tree["textures"][texture]["source"]]
        view = self.tree["bufferViews"][image["bufferView"]]
        start = view.get("byteOffset", 0)
        return Image.open(io.BytesIO(self.data[start : start + view["byteLength"]]))

    @staticmethod
    def place(node):
        if "matrix" in node:
            return np.array(node["matrix"]).reshape(4, 4).T
        x, y, z, w = node.get("rotation", [0, 0, 0, 1])
        turn = np.array([
            [1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
            [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
            [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]])
        at = np.eye(4)
        at[:3, :3] = turn * np.array(node.get("scale", [1, 1, 1]))
        at[:3, 3] = node.get("translation", [0, 0, 0])
        return at

    def walk(self, which, at, path):
        node = self.tree["nodes"][which]
        at, path = at @ self.place(node), path + "/" + node.get("name", "")
        for piece in self.tree["meshes"][node["mesh"]]["primitives"] if "mesh" in node else []:
            has = piece["attributes"]
            normals = self.numbers(has["NORMAL"]) @ np.linalg.inv(at[:3, :3])
            self.parts.append({
                "path": path,
                "material": self.tree["materials"][piece["material"]],
                "at": self.numbers(has["POSITION"]) @ at[:3, :3].T + at[:3, 3],
                "normals": normals / np.linalg.norm(normals, axis=1, keepdims=True).clip(1e-9),
                "faces": self.numbers(piece["indices"]).reshape(-1, 3).astype(np.int64),
                "uv": self.numbers(has["TEXCOORD_0"]) if "TEXCOORD_0" in has else None,
                "shade": self.numbers(has["TEXCOORD_1"]) if "TEXCOORD_1" in has else None})
        for child in node.get("children", []):
            self.walk(child, at, path)


def made_of(material):
    name = material.get("name", "black")
    return next(made for start, made in MADE_OF.items() if name.startswith(start))


def pane(at):
    """Which window it is, as `Shape::pane` says it."""
    middle, size = (at.min(0) + at.max(0)) / 2, np.ptp(at, axis=0)
    if size[2] > size[0] and abs(middle[0]) > 0.1:
        return (middle[2], middle[1], 1.0, np.sign(middle[0]))
    return (0.0, middle[1], 0.0, np.sign(middle[2]))


# How much of its triangles each of our meshes keeps: what's far too fine, or behind glass, less.
KEEPS = {"paint": 0.55, "matte": 0.35, "glass": 0.5, "tyre": 0.55, "rim": 0.8}


def all_over(at, normals, faces, open_, apart=0.005):
    """Its corners, and places between them as if it were drawn: where, which way, and how open."""
    a, b, c = (at[faces[:, i]] for i in range(3))
    area = np.linalg.norm(np.cross(b - a, c - a), axis=1) / 2
    which = np.repeat(np.arange(len(faces)), np.ceil(area / apart**2 * 1.5).astype(int).clip(1, 4000))
    u, v = np.random.default_rng(1).random((2, len(which)))
    u, v = np.where(u + v > 1, 1 - u, u), np.where(u + v > 1, 1 - v, v)
    shares = np.column_stack([1 - u - v, u, v])
    of = lambda what: np.concatenate([what[faces].reshape(-1, what.shape[1]), np.einsum("nk,nkd->nd", shares, what[faces[which]])])
    facing = of(normals)
    return of(at), facing / np.linalg.norm(facing, axis=1, keepdims=True).clip(1e-9), of(open_[:, None])[:, 0]


def fewer(at, normals, faces, open_, keep):
    """The same surface with fewer triangles, flat parts first. Its normals and its shade are those at
    the same place of the old one, not just of a corner nearby: or what it mirrors would ripple."""
    spots, to = np.unique(np.round(at, 5), axis=0, return_inverse=True)
    joined = to.reshape(-1)[faces]
    joined = joined[(joined[:, 0] != joined[:, 1]) & (joined[:, 1] != joined[:, 2]) & (joined[:, 0] != joined[:, 2])]
    if len(joined) < 60:
        return at, normals, faces, open_
    out, tri = fast_simplification.simplify(spots.astype(np.float32), joined.astype(np.int32), 1 - keep, agg=3)
    # Each corner of each triangle looks for its own, as an edge has two normals in one spot.
    flat = np.cross(out[tri[:, 1]] - out[tri[:, 0]], out[tri[:, 2]] - out[tri[:, 0]])
    flat /= np.linalg.norm(flat, axis=1, keepdims=True).clip(1e-12)
    spot, face = out[tri].reshape(-1, 3), np.repeat(flat, 3, axis=0)
    # How far away its spot is, and how far its normal is turned.
    old, facing, shade = all_over(at, normals, faces, open_)
    _, best = cKDTree(np.hstack([old, facing * 0.014])).query(np.hstack([spot, face * 0.014]))
    # Corners in one spot that found the same normal are one corner again.
    key = np.column_stack([tri.reshape(-1), best])
    _, first, back = np.unique(key, axis=0, return_index=True, return_inverse=True)
    return spot[first], facing[best[first]], back.reshape(-1, 3), shade[best[first]]


def simpler(at, normals, faces, open_, size):
    """Corners within `size` metres that face the same way become one: for what's far too fine."""
    axis = np.abs(normals).argmax(1)
    face = axis * 2 + (normals[np.arange(len(at)), axis] > 0)
    key = np.column_stack([np.round(at / size).astype(np.int64), face])
    _, to, count = np.unique(key, axis=0, return_inverse=True, return_counts=True)
    to = to.reshape(-1)
    def mean(of):
        total = np.zeros((len(count), of.shape[1]))
        np.add.at(total, to, of)
        return total / count[:, None]
    faces = to[faces]
    whole = (faces[:, 0] != faces[:, 1]) & (faces[:, 1] != faces[:, 2]) & (faces[:, 0] != faces[:, 2])
    normals = mean(normals)
    normals /= np.linalg.norm(normals, axis=1, keepdims=True).clip(1e-9)
    return mean(at), normals, faces[whole], mean(open_[:, None])[:, 0]


def split(faces, at):
    """Pieces of a mesh that aren't joined: a window on the left and one on the right."""
    left = at[faces].mean(1)[:, 0] < 0
    return [faces[left], faces[~left]]


def convert(model):
    meshes = {name: [] for name in MESHES}
    shade = next(p["material"]["occlusionTexture"]["index"] for p in model.parts
                 if "occlusionTexture" in p["material"])
    shade = np.asarray(model.picture(shade).convert("RGB"))[:, :, 0] / 255.0
    for part in model.parts:
        path, name = part["path"], part["path"].rsplit("/", 1)[1]
        # The front wheels are turned, so the right rear one stands for all four. (It faces back.)
        wheel = "Wheel" in path and "Steering" not in path
        if name in LEFT_OUT or (wheel and "WheelRearL" not in path):
            continue
        mesh, colour, stuff = made_of(part["material"])
        at = part["at"].copy()
        at -= [SIDE, RADIUS, REAR] if wheel else [0, 0, (FRONT + REAR) / 2]
        # It looks along +Z, and we drive along -Z. A wheel's face is to the right, as in ends.rs.
        turn = np.array([1, 1, 1] if wheel else [-1, 1, -1])
        at, normals = at * turn * SCALE, part["normals"] * turn
        open_ = np.ones(len(at))
        if part["shade"] is not None:
            high, wide = shade.shape
            u, v = (part["shade"] % 1.0).T
            open_ = shade[(v * high).astype(int).clip(0, high - 1), (u * wide).astype(int).clip(0, wide - 1)]
            open_ = 1 - 0.9 * (1 - open_)
        faces = part["faces"]
        if name.endswith("Wipers"):
            at, normals, faces, open_ = fewer(at, normals, faces, open_, 0.3)
        if "BrakePad" in name:
            at, normals, faces, open_ = simpler(at, normals, faces, open_, 0.006)
        if "nterior" in path and mesh == "matte":
            # The painted shade knows the cabin, but not that it lies behind dark glass and under a roof.
            open_ = open_ * 0.55
        if wheel:
            mesh = "rim" if mesh == "chrome" else "tyre"
        if mesh == "glass" and "Side" in name:
            for side in split(faces, at):
                used, faces_ = np.unique(side, return_inverse=True)
                meshes[mesh].append((at[used], normals[used], faces_.reshape(-1, 3), pane(at[used]), None))
            continue
        look = pane(at) if mesh == "glass" else (*colour, 1.0 + 2.0 * stuff)
        meshes[mesh].append((at, normals, faces, look, None if mesh == "glass" else open_))
    return meshes


def thinned(meshes):
    for name, keep in KEEPS.items():
        pieces = []
        for at, normals, faces, look, open_ in meshes[name]:
            *piece, thin = fewer(at, normals, faces, np.ones(len(at)) if open_ is None else open_, keep)
            pieces.append((*piece, look, None if open_ is None else thin))
        meshes[name] = pieces
    return meshes


def write(meshes, path):
    """`meshes` has the pieces of each mesh, in the order that car_body/model.rs reads them."""
    out = io.BytesIO()
    for name, pieces in meshes.items():
        looks = [piece[3] for piece in pieces]
        if not pieces:
            out.write(struct.pack("<3I6f", *[0] * 9))
            continue
        at = np.concatenate([p[0] for p in pieces])
        normals = np.concatenate([p[1] for p in pieces])
        open_ = np.concatenate([np.ones(len(p[0])) if p[4] is None else p[4] for p in pieces])
        which = np.concatenate([np.full(len(p[0]), i) for i, p in enumerate(pieces)])
        first = np.cumsum([0] + [len(p[0]) for p in pieces[:-1]])
        faces = np.concatenate([p[2] + f for p, f in zip(pieces, first)])
        low, size = at.min(0), np.ptp(at, axis=0).clip(1e-6)
        out.write(struct.pack("<3I6f", len(at), len(faces) * 3, len(looks), *low, *size))
        out.write(np.asarray(looks, "<f4").tobytes())
        out.write(np.round((at - low) / size * 65535).astype("<u2").tobytes())
        out.write(np.round(normals * 32767).astype("<i2").tobytes())
        out.write(which.astype(np.uint8).tobytes())
        out.write(np.round(open_.clip(0, 1) * 255).astype(np.uint8).tobytes())
        out.write(faces.astype("<u4").tobytes())
        print(f"{name}: {len(at)} corners, {len(faces)} triangles, {at.min(0).round(2)} to {at.max(0).round(2)}, open {open_.mean():.2f}")
    open(path, "wb").write(out.getvalue())
    print(f"{out.tell() / 1e6:.1f} MB")


if __name__ == "__main__":
    write(dress(thinned(convert(Model(sys.argv[1])))), sys.argv[2])
