#!/usr/bin/env python3
"""Packs the Ironvale GT 1969 by TimBorozdin (CC-BY 4.0) for the game, as car.py does CarConcept.

    python3 tools/ironvale.py Ironvale_GT_1969_fix1_jpg.glb RAW.bin
    python3 tools/car_steps.py RAW.bin game/assets/car/ironvale.bin

Its pictures have one even colour for each part, so no pictures are needed: each face takes its
colour, its roughness and its shade from them, and becomes paint, chrome, glass or matte."""
import sys
from concurrent.futures import ThreadPoolExecutor

import numpy as np
from car import CARPET, CLOTH, JOINT, LEATHER, PLASTIC, RUBBER, STEEL, TRIM, Model, fewer, pane, write
from ironvale_lamps import dress, outwards
from ironvale_skin import Bonnet, joint, slim

WHEELBASE, AXLE = 2.55, 1.4
SCALE = WHEELBASE / (2 * AXLE)
# The right rear wheel stands for all four. This is where its middle is.
WHEEL, HUB = "_RR", (0.795, 0.3434, 1.4)
WHEEL_PARTS = ("Tire", "Rim", "Spoke", "Hub", "Lug", "Nut_seat", "Sidewall", "Wheel_bead", "Drum", "Disc", "Caliper", "Rotor")
# What the matte parts are made of, by their names.
STUFF = [
    (("Tire", "Sidewall", "Seal", "Blade", "Lamp_gasket", "Interior_welt"), RUBBER),
    (("Carpet", "Floor_mat", "Luggage", "Boot_", "Package", "Axle_shelf", "Squab"), CARPET),
    (("Headliner", "Belt_web", "Lap_strap", "Rear_belt"), CLOTH),
    (("Seat_", "Rear_seat", "Rear_back", "Backrest", "Headrest", "Door_card", "Door_insert", "Door_flute", "Armrest", "Rear_arm",
      "Quarter_trim", "Console", "Rear_median", "Rear_center"), LEATHER),
    (("Dash", "Binnacle", "Brow", "Fascia", "Glove", "Column", "Door_cap", "Quarter_cap", "Pad", "Lower_pad"), PLASTIC),
]
# What moves with a door, and with each of the lids. Everything else stays with the body.
DOOR = ("Door_", "Armrest", "Crank", "Escutcheon", "Handle", "Knob", "Latch_L", "Latch_R", "Lock_", "Mirror_Pod", "Mirror_Seal",
        "Mirror_Silver", "Mirror_foot", "Mirror_stalk", "Pull_foot", "Release_handle", "Reveal_Door", "Seal_Door", "Rosette", "Waist_pad")
STAYS = ("Door_striker",)
BONNET = ("Hood", "Insulation")
BOOT = ("Trunk_lid",)
# The steering wheel turns round its middle, and leans this far back. The needles are ours.
STEERING = ("Steering_rim", "Steering_inlay", "Horn")
STEERING_AT, LEAN = np.array((-0.3635, 0.7085, -0.103)), 0.452
NEEDLES = ("Dial0_Needle", "Dial1_Needle")
PANELS = ("left", "right", "bonnet", "boot")


def group(name):
    side = name.removesuffix("_Inner")[-2:]
    if name.startswith(DOOR) and not name.startswith(STAYS) and side in ("_L", "_R"):
        return "left" if side == "_L" else "right"
    if name.startswith(BONNET) and "link" not in name:
        return "bonnet"
    return "boot" if name.startswith(BOOT) else "body"


def linear(colour):
    colour = np.asarray(colour) / 255.0
    return np.where(colour < 0.04045, colour / 12.92, ((colour + 0.055) / 1.055) ** 2.4)


class Pictures:
    """Colour with how clear it is, shade with roughness and metal, and where the clear coat is."""

    def __init__(self, model):
        self.of = {}
        for material in model.tree["materials"]:
            pbr = material["pbrMetallicRoughness"]
            coat = material["extensions"]["KHR_materials_clearcoat"]["clearcoatTexture"]
            which = (pbr["baseColorTexture"], pbr["metallicRoughnessTexture"], coat)
            self.of[material["name"]] = [np.asarray(model.picture(one["index"]).convert("RGBA")) for one in which]

    def at(self, material, uv):
        found = []
        for picture in self.of[material]:
            high, wide = picture.shape[:2]
            u, v = (uv % 1.0).T
            found.append(picture[(v * high).astype(int).clip(0, high - 1), (u * wide).astype(int).clip(0, wide - 1)].astype(float))
        return found


def kinds(colours):
    """Groups of faces with nearly one colour, the largest first."""
    left = np.arange(len(colours))
    while len(left):
        middle = np.median(colours[left], axis=0)
        near = np.abs(colours[left] - middle).max(1) < 48
        if near.sum() < 0.2 * len(left):
            near = np.abs(colours[left] - colours[left[0]]).max(1) < 48
        yield left[near]
        left = left[~near]


def points(at, faces, apart):
    """Spots all over some triangles, and whose they are."""
    a, b, c = (at[faces[:, i]] for i in range(3))
    area = np.linalg.norm(np.cross(b - a, c - a), axis=1) / 2
    many = np.ceil(area / apart**2).astype(int).clip(1)
    which = np.repeat(np.arange(len(faces)), many)
    u, v = np.random.default_rng(1).random((2, len(which)))
    u, v = np.where(u + v > 1, 1 - u, u), np.where(u + v > 1, 1 - v, v)
    return a[which] + (b - a)[which] * u[:, None] + (c - a)[which] * v[:, None], which


def seen(at, faces, clear, views=70, pixel=0.013):
    """Which triangles anybody outside can see, through the windows too."""
    spots, whose = points(at, faces[~clear], pixel * 0.75)
    spots = spots.astype(np.float32)

    def view(i):
        # Evenly over the upper half of a ball, and a little below.
        high, turn = -0.12 + 1.12 * (i + 0.5) / views, i * 2.39996
        flat = np.sqrt(max(0.0, 1 - high * high))
        back = np.array([flat * np.cos(turn), high, flat * np.sin(turn)], np.float32)
        right = np.cross(np.array([0, 1, 0], np.float32), back)
        right /= np.linalg.norm(right)
        x, y = (((spots @ way) / pixel).astype(np.int32) + 300 for way in (right, np.cross(back, right)))
        spot, far = y * 600 + x, spots @ back
        nearest = np.full(600 * 600, -9.0, np.float32)
        order = np.argsort(far)
        nearest[spot[order]] = far[order]
        # Nearly the nearest is good enough, or small triangles would fall through.
        return np.unique(whose[far > nearest[spot] - 0.01])

    with ThreadPoolExecutor(3) as several:
        hit = np.concatenate(list(several.map(view, range(views))))
    every = np.ones(len(faces), bool)
    every[~clear] = np.bincount(hit, minlength=(~clear).sum()) > 0
    return every


def shade(pictures, part, smooth=6):
    """How open each corner is. It's looked up a little inside its faces, as the edge of a patch in the
    picture has some of the dark between the patches, and then evened out along the surface."""
    faces, uv = part["faces"], part["uv"]
    inside = uv[faces] * 0.7 + uv[faces].mean(1, keepdims=True) * 0.3
    found = pictures.at(part["material"]["name"], inside.reshape(-1, 2))[1][:, 0] / 255.0
    spots, to = np.unique(np.round(part["at"], 4), axis=0, return_inverse=True)
    corners = to.reshape(-1)[faces]
    count = np.bincount(corners.reshape(-1), minlength=len(spots)).clip(1)
    open_ = np.bincount(corners.reshape(-1), found, len(spots)) / count
    for _ in range(smooth):
        open_ = np.bincount(corners.reshape(-1), np.repeat(open_[corners].mean(1), 3), len(spots)) / count
    return open_[to.reshape(-1)]


def look(name, material, colour, rough, metal, coat):
    """Which mesh, in which colour, and what it's made of."""
    if material == "MI_IV_Signal_LOD0":
        return ("amber" if name.startswith("Side_marker_F") else "bulbs"), (1.0, 1.0, 1.0), 0
    if material == "MI_IV_Headlens_LOD0":
        # The ribs of the glass: they light up with the bulb behind them.
        return "lens", (1.0, 1.0, 1.0), 0
    if name == "Plate_blank":
        return "matte", (0.62, 0.58, 0.44), 0
    if material == "MI_IV_Body_LOD0" and coat > 128:
        return "paint", (1.0, 1.0, 1.0), 0
    if material == "MI_IV_Drive_LOD0" and colour[1] > colour[0] + 9:
        # Under the bonnet it's painted too, in a green that isn't our car's.
        colour = np.full(3, colour.mean())
    colour = tuple(linear(np.round(colour / 6) * 6))
    if metal > 150:
        return ("chrome", colour, 0) if rough < 90 else ("matte", colour, STEEL)
    return "matte", colour, next((stuff for starts, stuff in STUFF if name.startswith(starts)), 0)


def is_wheel(name):
    return name.startswith(WHEEL_PARTS) and name[-3:] in ("_FL", "_FR", "_RL", "_RR")


def placed(part, wheel):
    """It looks along +X, and we drive along -Z."""
    turned = lambda of: np.column_stack([of[:, 2], of[:, 1], -of[:, 0]])
    return (turned(part["at"]) - (HUB if wheel else (0, 0, 0))) * SCALE, turned(part["normals"])


def upright(of):
    """What leans with the steering wheel, as if that stood up straight."""
    sin, cos = np.sin(LEAN), np.cos(LEAN)
    return np.column_stack([of[:, 0], of[:, 1] * cos - of[:, 2] * sin, of[:, 1] * sin + of[:, 2] * cos])


# These are round and one looks straight at them: with fewer triangles they'd have corners.
ROUND = ("Rim_", "Hub_circle", "Hub_inset", "Hubcap", "Wheel_bead", "Disc_band", "Lamp_ring", "Lamp_shield", "Parabola", "Headlight_lens", "Mirror_Pod",
         "Front • wrap", "Rear • wrap")


def keep(name, mesh, count):
    """How much of its triangles a part keeps. Small ones with many are far too fine."""
    if name.startswith(ROUND):
        return 1
    if mesh == "paint":
        # See tools/zebra.py: with less, these get smudges in what they mirror.
        return 0.9 if any(part in name for part in ("valance", "splash", "rear_quarters")) else 0.6
    if mesh == "glass":
        return 0.35
    return 0.2 if count > 600 else 0.35


def area(at, faces):
    a, b, c = (at[faces[:, i]] for i in range(3))
    return np.linalg.norm(np.cross(b - a, c - a), axis=1).sum() / 2


def thinner(at, normals, faces, open_, share):
    """As `fewer`, but a narrow frame must not close over its own opening."""
    whole = area(at, faces)
    while share < 0.95:
        thin = fewer(at, normals, faces, open_, share)
        if abs(area(thin[0], thin[2]) / whole - 1) < 0.14:
            return thin
        share += 0.2
    return at, normals, faces, open_


def pieces(pictures, part, name, at, normals, faces, wheel):
    """A part as pieces of one look each, and the mesh that each belongs to."""
    material = part["material"]["name"]
    if "Glass" in material or name.startswith("Headlight_lens"):
        thin = thinner(at, normals, faces, np.ones(len(at)), keep(name, "glass", len(faces)))
        yield "glass", (*thin[:3], pane(at), None)
        return
    if name.startswith("Parabola"):
        # The mirror of a lamp glows with its bulb, most round the middle.
        out = np.linalg.norm((at - (at.min(0) + at.max(0)) / 2)[:, :2], axis=1)
        yield "lens", (at, normals, outwards(at, normals, faces.copy()), (1.0, 1.0, 1.0, 1.0), 0.28 - 0.20 * out / out.max())
        return
    colour, orm, coat = pictures.at(material, part["uv"][faces].mean(1))
    # What the artist painted is for a lamp from everywhere. In the cabin there's less of it.
    open_ = shade(pictures, part)
    if "Body" in material:
        # Most of what paint shows is the sky in its clear coat.
        open_ = 1 - 0.55 * (1 - open_)
    if "Cabin" in material:
        open_ = open_ * 0.6
    for some in kinds(np.column_stack([colour[:, :3], coat[:, :1]])):
        median = lambda of: np.median(of[some], axis=0)
        mesh, tint, stuff = look(name, material, median(colour)[:3], *median(orm)[1:3], median(coat)[0])
        if mesh == "chrome" and not name.startswith("Mirror") and slim(at, faces[some]):
            stuff = TRIM
        used, corners = np.unique(faces[some], return_inverse=True)
        piece = (at[used], normals[used], corners.reshape(-1, 3), open_[used])
        *piece, thin = thinner(*piece, keep(name, mesh, len(some)))
        if wheel:
            mesh = "rim" if mesh == "chrome" else "tyre"
        if mesh in ("chrome", "rim"):
            # It shows what's round it, and hardly a lamp from everywhere.
            thin = 1 - 0.45 * (1 - thin)
        if mesh == "lens":
            thin = np.full_like(thin, 0.05)
        yield mesh, (*piece, (*tint, 1.0 + 2.0 * stuff), thin)


def sights(parts):
    """For each part which triangles one sees with all shut, and which only when something is open."""
    first = np.cumsum([0] + [len(p[3]) for p in parts])
    at = np.concatenate([p[3] for p in parts])
    faces = np.concatenate([p[2]["faces"] + f for p, f in zip(parts, first)])
    repeat = lambda of: np.repeat(of, [len(p[2]["faces"]) for p in parts])
    clear = repeat(["Glass" in p[2]["material"]["name"] for p in parts])
    body = repeat([group(p[0]) == "body" for p in parts])
    shut = seen(at, faces, clear)
    open_ = shut.copy()
    for some in (body, ~body):
        open_[some] |= seen(at, faces[some], clear[some])
    print(f"{len(faces)} triangles, {shut.sum()} seen with all shut, {open_.sum()} with something open")
    ends = np.cumsum([len(p[2]["faces"]) for p in parts])[:-1]
    return zip(np.split(shut, ends), np.split(open_ & ~shut, ends))


def convert(model):
    names = ["paint", "chrome", "matte", "glass", "lens", "bulbs", "amber", "tyre", "rim"]
    names += [f"{panel} {mesh}" for panel in PANELS for mesh in ("paint", "matte", "chrome", "glass", "under")]
    meshes = {name: [] for name in [*names, "bay matte", "bay chrome", "steering"]}
    pictures = Pictures(model)
    body = []
    for part in model.parts:
        name = part["path"].rsplit("/", 1)[1]
        wheel = is_wheel(name)
        if wheel and name.endswith(WHEEL):
            for mesh, piece in pieces(pictures, part, name, *placed(part, True), part["faces"], True):
                meshes[mesh].append(piece)
        elif name.startswith(STEERING):
            at, normals = placed(part, False)
            for mesh, (at, normals, *rest) in pieces(pictures, part, name, at, normals, part["faces"], False):
                meshes["steering"].append((upright(at - STEERING_AT), upright(normals), *rest))
        elif not wheel and name not in NEEDLES:
            at, normals = placed(part, False)
            if name == "Plate_lip":
                # The chrome behind the number plate. It lay 1 to 2 mm behind it, and bent_car.wesl makes
                # chrome up to 2.5 mm thicker from afar: it came through the plate. Metres.
                at = at - (0.0, 0.0, 0.003)
            body.append((name, group(name), part, at, normals))
    bonnet = next(Bonnet(at, normals, part["faces"]) for name, _, part, at, normals in body if name == "Hood")
    body = [(name, where, part, *(bonnet.calm(at, normals) if where == "bonnet" else (at, normals))) for name, where, part, at, normals in body]
    for (name, where, part, at, normals), (shut, later) in zip(body, sights(body)):
        if name.endswith("_Inner"):
            # Right under the skin: only its edge could be seen.
            shut, later = np.zeros_like(shut), shut | later
        if name.startswith("Parabola"):
            # Whole: it shows through a fluted glass, and it glows.
            shut, later = np.ones_like(shut), np.zeros_like(later)
        if name.startswith("Jamb_Door"):
            # A sheet over the whole doorway. Its rim is what we need.
            y, z = at[part["faces"]].mean(1)[:, 1:].T
            later &= (np.abs(z - 0.03) > 0.49) | (y < 0.27)
            shut &= later
        for which, hidden in ((shut, False), (later, True)):
            if not which.any():
                continue
            for mesh, piece in pieces(pictures, part, name, at, normals, part["faces"][which], False):
                if hidden:
                    # Seen for a moment: no paint and no lamps of its own.
                    bright = mesh == "chrome" and where == "body"
                    mesh = "bay chrome" if bright else "bay matte" if where == "body" else f"{where} under"
                elif where != "body":
                    mesh = f"{where} {mesh}"
                meshes[mesh].append(piece)
    for name, where, part, at, normals in body:
        # Seen along which axis, and how far up: a door's window begins there.
        edge = {"Door_L": (0, 0.735), "Door_R": (0, 0.735), "Hood": (1,)}.get(name)
        if edge:
            line = joint(at, normals, part["faces"], *edge)
            meshes[f"{where} matte"].append((*line, (0.01, 0.01, 0.01, 1.0 + 2.0 * JOINT), np.full(len(line[0]), 0.1)))
    middle = lambda start: [(at.min(0) + at.max(0)) / 2 for name, _, _, at, _ in body if name.startswith(start)]
    dress(meshes, middle("Parabola"), middle("Plate_blank")[0])
    return meshes


def few_looks(meshes):
    """Pieces that look the same become one: the format has room for 256 of them in a mesh."""
    for name, pieces in meshes.items():
        same = {}
        for piece in pieces:
            same.setdefault(tuple(np.round(piece[3], 4)), []).append(piece)
        meshes[name] = []
        for look_, group in same.items():
            first = np.cumsum([0] + [len(p[0]) for p in group])
            meshes[name].append((
                np.concatenate([p[0] for p in group]), np.concatenate([p[1] for p in group]),
                np.concatenate([p[2] + f for p, f in zip(group, first)]), look_,
                None if group[0][4] is None else np.concatenate([p[4] for p in group])))
        print(f"{name}: {len(meshes[name])} looks")
    return meshes


if __name__ == "__main__":
    write(few_looks(convert(Model(sys.argv[1]))), sys.argv[2])
