// Grass, blade by blade: see blades/tile.rs for what a mesh holds.
import bevy_pbr::render::{mesh_functions, forward_io::{Vertex, decompress_vertex}, mesh_view_bindings::{view, globals}, view_transformations::position_world_to_clip};
import long_detour::look::{light::{SUN, exposed, sunshine, haze, weather}, crown::{wind, lit}};
import long_detour::look::sums::{halfway, power};

/// Height, how much grows, sun past hills and woods, how dry: soil.rs.
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<storage, read> soil: array<vec4<f32>>;
const TILE: f32 = 2.0;
const CELLS: i32 = 128;
const CELL: f32 = 0.5;

struct Blade {
    @builtin(position) position: vec4<f32>,
    @location(0) world: vec4<f32>,
    @location(1) sunlit: vec3<f32>,
    @location(2) sky: vec3<f32>,
    /// The air's own light, and the sun as worked out beforehand.
    @location(3) air: vec4<f32>,
}

fn cell(c: vec2<i32>) -> vec4<f32> {
    return soil[(c.y & (CELLS - 1)) * CELLS + (c.x & (CELLS - 1))];
}

fn soil_at(p: vec2<f32>) -> vec4<f32> {
    let q = p / CELL;
    let i = vec2<i32>(floor(q));
    let f = fract(q);
    return mix(mix(cell(i), cell(i + vec2<i32>(1, 0)), f.x), mix(cell(i + vec2<i32>(0, 1)), cell(i + vec2<i32>(1, 1)), f.x), f.y);
}

/// Three numbers of its own for each tile.
fn dice(at: vec2<f32>) -> vec3<f32> {
    let i = vec2<u32>(vec2<i32>(round(at)));
    var v = vec3<u32>(i, i.x ^ 0x5bd1e995u) * 1664525u + 1013904223u;
    v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y;
    v = v ^ (v >> vec3<u32>(16u));
    v.x += v.y * v.z; v.y += v.z * v.x; v.z += v.x * v.y;
    return vec3<f32>(v >> vec3<u32>(8u)) / 16777216.0;
}

/// Which share of the blades is still there that far off. `LEVELS` in blades/tile.rs goes by it.
fn standing(away: f32) -> f32 { return power(4.0 / max(away, 4.0), 1.2); }

/// How far the car presses the grass down here, 0 to 1. Behind it, it takes a while to rise.
fn pressed(p: vec3<f32>) -> f32 {
    let arm = p - weather.car.xyz;
    if (dot(arm, arm) > 80.0) { return 0.0; }
    let ahead = weather.ahead.xyz;
    let along = dot(arm, ahead);
    let aside = dot(arm, normalize(vec3<f32>(-ahead.z, 0.0, ahead.x)));
    let there = (1.0 - smoothstep(2.1, 2.5, along)) * smoothstep(-2.3 - weather.car.w, -2.1, along);
    return there * (1.0 - smoothstep(0.85, 1.15, abs(aside)));
}

/// Where the air goes that the car drags along: with it and away from it, more the faster it is.
fn draught(p: vec3<f32>) -> vec2<f32> {
    let arm = p - weather.car.xyz;
    if (dot(arm, arm) > 500.0) { return vec2<f32>(0.0); }
    let fast = clamp((weather.car.w - 0.8) / 3.2, 0.0, 1.0);
    let ahead = normalize(weather.ahead.xz + vec2<f32>(0.0, 0.0001));
    let right = vec2<f32>(-ahead.y, ahead.x);
    let along = dot(arm.xz, ahead);
    let aside = dot(arm.xz, right);
    let near = exp(-0.35 * max(abs(aside) - 1.0, 0.0)) * (1.0 - smoothstep(0.0, 3.5, along)) * smoothstep(-5.0 - 13.0 * fast, -2.0, along);
    let flutter = 0.75 + 0.25 * sin(globals.time * 15.0 + p.x * 3.0 + p.z * 1.7);
    return (ahead * 0.75 + right * sign(aside) * 0.6) * (fast * near * flutter);
}

/// Half a blade's width at `up`, 0 to 1, in metres.
fn half_width(up: f32, stalk: bool, own: f32) -> f32 {
    if (stalk) { return select(0.0009, (0.0055 + 0.0045 * own) * select(1.0, 0.7, up > 0.88), up > 0.77); }
    return (0.0024 + 0.0020 * own) * (1.0 - 0.55 * up * up);
}

struct Bent { middle: vec3<f32>, tip: vec3<f32> }

/// The curve of a blade: from its root towards `middle`, and from there to its tip.
fn bent(root: vec3<f32>, lean: vec2<f32>, tall: f32, droop: f32, under: f32) -> Bent {
    var out: Bent;
    let to = vec3<f32>(lean.x, 0.0, lean.y);
    out.middle = root + tall * (vec3<f32>(0.0, 0.86, 0.0) + to * 0.16 * droop);
    out.tip = root + tall * (vec3<f32>(0.0, 1.0 - 0.55 * droop * droop, 0.0) + to * 0.82 * droop);
    // Wind: a wave over the meadow, and each blade's own trembling.
    let sway = wind(root) + 0.05 * sin(globals.time * 4.3 + root.x * 9.0 + root.z * 7.0);
    let blown = vec3<f32>(1.0, 0.0, 0.5) * sway * tall;
    let swept = draught(root);
    let blast = vec3<f32>(swept.x, -0.35 * length(swept), swept.y) * tall;
    out.middle += blown * 0.30 + blast * 0.35;
    out.tip += blast + blown * 0.95 - vec3<f32>(0.0, 0.25 * abs(sway) * tall, 0.0);
    // The car lays them down the way it goes.
    let ahead = weather.ahead.xyz * tall;
    out.middle = mix(out.middle, root + ahead * 0.5 + vec3<f32>(0.0, 0.03, 0.0), under);
    out.tip = mix(out.tip, root + ahead + vec3<f32>(0.0, 0.04, 0.0), under);
    return out;
}

/// What a blade gives back of the light: green to straw, paler at the tip, and rain greens it all.
fn coloured(dry: f32, tuft: f32, own: f32, up: f32, stalk: bool) -> vec3<f32> {
    let straw = vec3<f32>(0.42, 0.33, 0.155);
    if (stalk) { return mix(straw * 0.8, vec3<f32>(0.47, 0.345, 0.25), smoothstep(0.7, 0.85, up)); }
    let green = mix(vec3<f32>(0.066, 0.168, 0.042), vec3<f32>(0.145, 0.240, 0.065), own);
    // Most tufts are of one mind, with a dead blade here and there.
    let old = clamp(smoothstep(0.60, 1.45, dry * 0.75 + tuft * 0.45) + 0.9 * step(0.88, fract(own * 17.0)) + 0.25 * up * up, 0.0, 1.0);
    return mix(green, straw, old * (1.0 - 0.25 * weather.wet));
}

/// The race track's lawn, the colours of `mown` in track.wesl: dark at the root, pale where it was cut.
fn lawn(dry: f32, own: f32, up: f32) -> vec3<f32> {
    let ground = mix(vec3<f32>(0.010, 0.040, 0.003), vec3<f32>(0.082, 0.084, 0.018), dry);
    return ground * mix(0.8, 2.2, up) * mix(0.7, 1.35, own) + vec3<f32>(0.006, 0.008, 0.002) * up;
}

@vertex
fn vertex(packed: Vertex) -> Blade {
    var out: Blade;
    out.position = vec4<f32>(0.0, 0.0, -1.0, 1.0);
    let v = decompress_vertex(packed, packed.instance_index);
    let corner = mesh_functions::get_world_from_local(packed.instance_index)[3].xyz;
    let own = dice(corner.xz);
    let stalk = v.color.z > 0.5;
    let tuft = fract(v.color.w + own.z);
    // The same tile lies differently everywhere.
    let turn = vec2<f32>(cos(own.z * 6.2831853), sin(own.z * 6.2831853));
    let arm = vec2<f32>(v.color.x * turn.x - v.color.y * turn.y, v.color.x * turn.y + v.color.y * turn.x);
    let at = corner.xz + fract(v.position.xz + own.xy) * TILE + arm;
    var ground = soil_at(at);
    // Below zero it's the race track's lawn: how dry that is begins at -1.
    let cut = ground.w < -0.5;
    if (cut) { ground.w = -1.0 - ground.w; }
    let away = distance(vec3<f32>(at.x, ground.x, at.y), view.world_position);
    let share = standing(away);
    // The last ones to stand grow out of the ground, or back into it.
    let there = share * min(ground.y * 9.0, 1.0);
    let grown = clamp((there - v.position.y) / (0.12 * share) , 0.0, 1.0) * (1.0 - smoothstep(25.0, 29.5, away));
    // Seed heads come in drifts, where it's dry.
    if (grown <= 0.0 || (stalk && v.uv_b.x > mix(0.12, 1.0, smoothstep(0.35, 1.0, ground.w)) * smoothstep(0.12, 0.45, ground.y))) { return out; }

    // Low at the gravel, taller out in the meadow; a tuft grows together.
    var size = mix(0.10, 0.56, smoothstep(0.0, 0.95, ground.y)) * (0.5 + 0.85 * tuft * tuft + 0.15 * ground.w);
    // A mower leaves all of them nearly the same.
    if (cut) { size = 0.075 + 0.03 * tuft; }
    let tall = select(size * (0.6 + 0.6 * v.uv_b.x), 0.16 + size * (0.85 + 0.5 * fract(v.uv_b.y * 7.0)), stalk) * mix(0.35, 1.0, grown);
    // Short ones stand up, long ones hang over.
    var droop = (0.25 + 0.75 * v.uv_b.y) * smoothstep(0.0, 0.35, tall + 0.08);
    if (stalk) { droop = 0.16 + 0.44 * v.uv_b.y * v.uv_b.y; }
    // Out from the middle of the tuft, those without one anywhere.
    let round = v.uv_b.y * 6.2831853 + own.x * 6.0;
    let lean = normalize(arm * 14.0 + 0.55 * vec2<f32>(cos(round), sin(round)) + vec2<f32>(0.001, 0.0));
    let under = pressed(vec3<f32>(at.x, ground.x, at.y));
    let root = vec3<f32>(at.x, ground.x - 0.015, at.y);
    let b = bent(root, lean, tall, droop, under);

    let up = v.uv.y;
    let p = mix(mix(root, b.middle, up), mix(b.middle, b.tip, up), up);
    let along = normalize(mix(b.middle - root, b.tip - b.middle, up) + vec3<f32>(0.0, 1e-5, 0.0));
    let V = normalize(view.world_position - p);
    // Never quite edge on, or half of them would be gone.
    let flat = vec3<f32>(-lean.y, 0.0, lean.x);
    var facing_us = cross(along, V);
    facing_us = facing_us / max(length(facing_us), 1e-4);
    facing_us *= select(-1.0, 1.0, dot(facing_us, flat) >= 0.0);
    let across = normalize(mix(flat, facing_us, 0.55));
    // Those that stay make up for those that went, and none gets thinner than a pixel.
    let pixel = 2.0 * away / (view.clip_from_view[1][1] * view.main_pass_viewport.w);
    let wide = max(half_width(up, stalk, v.uv_b.x) * select(1.0, 1.7, cut) * clamp(tall * 3.3, 0.35, 1.0) * power(share, -0.6), pixel * select(0.42, 0.26, stalk && up < 0.77));
    let world = vec4<f32>(p + across * v.uv.x * wide, 1.0);

    // A blade is a shallow gutter; further off what counts is the meadow as a whole.
    var n = cross(across, along);
    n *= select(-1.0, 1.0, n.y >= 0.0);
    n = normalize(n + across * v.uv.x * 0.45 + vec3<f32>(0.0, 0.35 + 0.05 * min(away, 20.0), 0.0));
    // Down between the blades it's dark, and so low a sun only finds their upper ends.
    let level = clamp((p.y - ground.x) / (size * 0.85), 0.0, 1.0);
    let open = mix(0.10, 1.0, smoothstep(0.0, 1.0, level));
    let passes = select(0.48, 0.62, stalk && up > 0.7);
    let light = lit(p, n, V, open, passes, 0.0);
    let gleam = power(max(dot(n, halfway(V, SUN)), 0.0), 24.0) * (0.25 + 0.5 * weather.wet);
    var finds = mix(0.05, 1.0, smoothstep(0.15, 1.0, level));
    var tint = coloured(ground.w, tuft, v.uv_b.x, up, stalk);
    if (cut) { tint = lawn(ground.w, v.uv_b.x, up); }
    // Each ear is darker where it grows from the stalk.
    if (stalk && up > 0.7 && away < 9.0) { finds *= mix(0.45, 1.0, min(abs(v.uv.x) * 0.6, 1.0)); }
    let air = haze(p);
    out.sunlit = exposed(light.sun * (tint + gleam * 0.35) * finds) * air.a;
    out.sky = exposed(light.sky * tint) * air.a;
    out.air = vec4<f32>(exposed(air.rgb), ground.z);
    out.world = world;
    out.position = position_world_to_clip(world.xyz);
    return out;
}

@fragment
fn fragment(in: Blade) -> @location(0) vec4<f32> {
    let sun = sunshine(in.world, vec3<f32>(0.0, 1.0, 0.0), in.position.xy, in.air.w);
    return vec4<f32>(max(in.sunlit, vec3<f32>(0.0)) * sun + max(in.sky, vec3<f32>(0.0)) + in.air.rgb, 1.0);
}
