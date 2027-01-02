#!/usr/bin/env python3
"""The last step for each car's model: an eighth to a fifth less to download, and not a corner changed.

    python3 tools/car_steps.py RAW.bin game/assets/car/howl.bin
    python3 tools/car_steps.py --back game/assets/car/howl.bin RAW.bin

`car.py`, `ironvale.py`, `painted.py` and `racer.py` write a raw one; `zebra.py` reads one. The game reads
only what this writes, with `game/src/car_body/packed.rs`. Corners come in the order their triangles use them,
and of each number only how far it is from the one before. Needs nothing but Python.
"""

import struct
import sys
from array import array
from math import sqrt

# The meshes of a car with pictures: eleven, five for each of four panels, and two bays.
PAINTED = 11 + 4 * 5 + 2


def meshes_of(raw):
    """Each mesh: what stands at its head, its corners' columns and its triangles."""
    at, meshes = 0, []

    def many(kind, count):
        nonlocal at
        numbers = array(kind)
        numbers.frombytes(raw[at : at + count * numbers.itemsize])
        at += count * numbers.itemsize
        return numbers

    while at < len(raw):
        corners, indices, looks = struct.unpack_from("<3I", raw, at)
        at += 12
        head = many("B", 24 + looks * 16).tobytes()
        places, normals = many("H", corners * 3), many("h", corners * 3)
        columns = [places[k::3] for k in range(3)] + [normals[k::3] for k in range(3)] + [many("B", corners) for _ in range(2)]
        meshes.append([looks, head, columns, many("I", indices)])
        if len(meshes) == PAINTED and len(raw) - at == 4 * sum(len(mesh[2][0]) for mesh in meshes):
            for mesh in meshes:
                places = many("H", len(mesh[2][0]) * 2)
                mesh[2] += [places[0::2], places[1::2]]
    assert at == len(raw), "this isn't a raw model of a car"
    return meshes


def raw_of(meshes):
    out, last = b"", b""
    for looks, head, columns, indices in meshes:
        out += struct.pack("<3I", len(columns[0]), len(indices), looks) + head
        out += woven("H", columns[:3]) + woven("h", columns[3:6]) + b"".join(array("B", c).tobytes() for c in columns[6:8])
        out += array("I", indices).tobytes()
        last += woven("H", columns[8:])
    return out + last


def woven(kind, columns):
    return array(kind, [number for corner in zip(*columns) for number in corner]).tobytes()


def planes(numbers, width):
    """First the lowest byte of each, then the next one of each."""
    return b"".join(bytes(number >> shift & 255 for number in numbers) for shift in range(0, width * 8, 8))


def folded(step, width):
    """Small steps up or down as small numbers from 0: 0, -1, 1, -2, 2 and so on."""
    whole = 256**width
    step %= whole
    return (whole - step) * 2 - 1 if step >= whole // 2 else step * 2


def steps(column, width):
    return planes([folded(now - before, width) for now, before in zip(column, [0, *column])], width)


def third(x, y):
    """How far a normal goes along the last side, when it's one long and goes so far along the others."""
    return round(sqrt(max(0, 32767**2 - x * x - y * y)))


def small(meshes):
    out = b""
    for looks, head, columns, indices in meshes:
        order = list(dict.fromkeys(indices))
        new = {corner: k for k, corner in enumerate(order)}
        columns = [[column[corner] for corner in order] for column in columns]
        x, y, z = columns[3:6]
        out += struct.pack("<4I", len(order), len(indices), looks, len(columns) > 8) + head
        for column in columns[:3] + [x, y]:
            out += steps(column, 2)
        out += planes([folded(abs(c) - third(a, b), 2) for a, b, c in zip(x, y, z)], 2)
        out += bytes(c < 0 for c in z)
        for column in columns[6:8]:
            out += steps(column, 1)
        for column in columns[8:]:
            out += steps(column, 2)
        # How far below the first corner nobody has used yet.
        newest, below = 0, []
        for corner in map(new.get, indices):
            below.append(newest - corner)
            newest = max(newest, corner + 1)
        out += planes(below, 4)
    return out


def back(packed):
    at, meshes = 0, []

    def numbers(count, width):
        nonlocal at
        parts = [packed[at + k * count : at + (k + 1) * count] for k in range(width)]
        at += count * width
        return [sum(byte << 8 * k for k, byte in enumerate(number)) for number in zip(*parts)]

    def unfolded(number):
        return -(number + 1) // 2 if number & 1 else number // 2

    def column(count, width, signed=False):
        now, all_ = 0, []
        for step in numbers(count, width):
            now = (now + unfolded(step)) % 256**width
            all_.append(now - 65536 if signed and now > 32767 else now)
        return all_

    while at < len(packed):
        corners, indices, looks, painted = struct.unpack_from("<4I", packed, at)
        head = packed[at + 16 : at + 40 + looks * 16]
        at += 40 + looks * 16
        columns = [column(corners, 2) for _ in range(3)]
        x, y = column(corners, 2, True), column(corners, 2, True)
        off, behind = numbers(corners, 2), numbers(corners, 1)
        z = [(third(a, b) + unfolded(c)) * (-1 if minus else 1) for a, b, c, minus in zip(x, y, off, behind)]
        columns += [x, y, z, column(corners, 1), column(corners, 1)]
        columns += [column(corners, 2) for _ in range(2 if painted else 0)]
        newest, used = 0, []
        for below in numbers(indices, 4):
            used.append(newest - below)
            newest = max(newest, newest - below + 1)
        meshes.append([looks, head, columns, used])
    return meshes


def same(a, b):
    """Whether both have the same triangles, to the last bit, in the same order."""

    def seen(mesh):
        looks, head, columns, indices = mesh
        corners = list(zip(*columns))
        return looks, head, [corners[i] for i in indices]

    return len(a) == len(b) and all(seen(one) == seen(other) for one, other in zip(a, b))


if __name__ == "__main__":
    source, target = sys.argv[-2:]
    with open(source, "rb") as file:
        given = file.read()
    if sys.argv[1] == "--back":
        made = raw_of(back(given))
    else:
        made = small(meshes_of(given))
        assert same(meshes_of(given), back(made)), "something got lost"
    with open(target, "wb") as file:
        file.write(made)
