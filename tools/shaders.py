#!/usr/bin/env python3
"""Checks the ground's shaders without building the game: wrong names, types and imports, in a second.

    python3 tools/shaders.py

Joins sums, light, skins, track and ground from game/src/look into one file, each way the game puts them
together (the long road, the race track in a browser, the race track on a computer of its own), with
stand-ins for what's Bevy's, and has naga check it. The first time it builds naga, which takes minutes.
It doesn't show whether the picture is right, nor whether the stand-ins still are like Bevy's.
"""

import pathlib
import re
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
LOOK = ROOT / "game/src/look"

BEVY = """
struct VertexOutput {
    @builtin(position) position: vec4<f32>, @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>, @location(2) uv: vec2<f32>, @location(3) uv_b: vec2<f32>,
    @location(5) color: vec4<f32>,
}
struct View {
    clip_from_world: mat4x4<f32>, view_from_world: mat4x4<f32>, world_from_view: mat4x4<f32>,
    world_position: vec3<f32>, exposure: f32,
}
struct Globals { time: f32 }
struct Cascade { far_bound: f32 }
struct Directional { cascades: array<Cascade, 4>, num_cascades: u32 }
struct Lights { directional_lights: array<Directional, 1> }
struct Probes {
    view_cubemap_index: i32, smallest_specular_mip_level_for_view: u32, intensity_for_view: f32,
}
@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var<uniform> globals: Globals;
@group(0) @binding(2) var<storage, read> lights: Lights;
@group(0) @binding(3) var<storage, read> light_probes: Probes;
@group(1) @binding(2) var environment_map_sampler: sampler;
fn fetch_directional_shadow(i: u32, p: vec4<f32>, n: vec3<f32>, z: f32, at: vec2<f32>) -> f32 {
    return 1.0;
}
"""
ONE = "@group(1) @binding(1) var specular_environment_map: texture_cube<f32>;\n"
MANY = "@group(1) @binding(1) var specular_environment_maps: binding_array<texture_cube<f32>, 8u>;\n"

WAYS = {
    "road": (("FOUR_SAMPLES",), ONE),
    "road-low": ((), ONE),
    "track-browser": (("TRACK", "ENVIRONMENT_MAP"), ONE),
    "track-native": (("TRACK", "ENVIRONMENT_MAP", "MULTIPLE_LIGHT_PROBES_IN_ARRAY"), MANY),
}


def holds(condition, on):
    words = re.sub(r"\w+", lambda m: str(m[0] in on or m[0].startswith("VERTEX_")), condition)
    return eval(words.replace("&&", " and ").replace("||", " or ").replace("!", " not "), {})


def end_of(text, at):
    """Where the statement, declaration or block that begins at `at` ends."""
    depth = 0
    for i in range(at, len(text)):
        if text[i] in "({[":
            depth += 1
        elif text[i] in ")}]":
            depth -= 1
            if depth == 0 and text[i] == "}" and not re.match(r"\s*(else|;)", text[i + 1 :]):
                return i + 1
        elif text[i] == ";" and depth == 0:
            return i + 1
    raise SystemExit("an @if without an end: " + text[at : at + 80])


def chosen(text, on):
    """`text` with only those `@if` parts that hold."""
    while found := re.search(r"@if\(([^)]*)\)\s*", text):
        end = end_of(text, found.end())
        kept = text[found.end() : end] if holds(found[1], on) else ""
        text = text[: found.start()] + kept + text[end:]
    return text


def joined(on, clouds):
    whole = ("enable wgpu_binding_array;\n" if clouds == MANY else "") + BEVY + clouds
    for name in ("sums", "light", "skins", "track", "meadow", "ground"):
        if name == "track" and "TRACK" not in on:
            continue
        text = re.sub(r"//[^\n]*", "", (LOOK / f"{name}.wesl").read_text())
        text = chosen(text, on)
        for names in re.findall(r"\bimport\b[^;]*?([\w{}, ]+);", text):
            for word in re.findall(r"\w+", names):
                if not re.search(rf"\b(fn|const|struct|var)\b(<[^>]*>)? {word}\b", whole):
                    raise SystemExit(f"{name}.wesl imports {word}, which isn't there")
        text = re.sub(r"\bimport\b[^;]*;", "", text)
        # Each file has its names for itself. What an earlier one calls the same is called otherwise here.
        for word in re.findall(r"^(?:fn|const) (\w+)", text, re.M):
            if re.search(rf"^(?:fn|const) {word}\b", whole, re.M):
                whole = re.sub(rf"\b{word}\b", f"{word}_before", whole)
        whole += text
    return whole.replace("constants::MATERIAL_BIND_GROUP", "3")


with tempfile.TemporaryDirectory() as folder:
    files = []
    for way, (on, clouds) in WAYS.items():
        files.append(pathlib.Path(folder) / f"{way}.wgsl")
        files[-1].write_text(joined(on, clouds))
    at = ROOT / "tools/shaders/Cargo.toml"
    sys.exit(subprocess.run(["cargo", "run", "-q", "--locked", "--manifest-path", at, "--", *files]).returncode)
