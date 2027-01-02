// Flames from the exhaust. Nothing is kept from frame to frame: each puff follows from its number, the
// time, and when the last bursts were. By fire.rs.
// position: which side, and two random numbers. uv: which corner; beyond 2 it's the light on the road.
import bevy_pbr::render::{forward_io::Vertex, mesh_view_bindings::{view, globals}, view_transformations::position_world_to_clip};
import long_detour::look::light::{exposed, hash};
import long_detour::look::sums::squared;

struct Flames {
    /// How the car moves, m/s.
    going: vec4<f32>,
    /// Where the left and the right pipe end.
    left: vec4<f32>,
    right: vec4<f32>,
    /// Which way the right one points, and how much of that is to the side.
    out: vec4<f32>,
    /// Where on the road the corners of their light lie, the left one's first.
    glow: array<vec4<f32>, 8>,
    /// Seconds since each burst began, how long it burns, how strong it is, and 1 if it's the boost.
    bursts: array<vec4<f32>, 5>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<storage, read> flames: Flames;

struct Puff {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) age: f32,
    @location(2) own: f32,
    @location(3) strength: f32,
    @location(4) road: f32,
    /// How blue it is, 0 to 1.
    @location(5) blue: f32,
}

/// As LIVES in fire.rs; and how soon the air stops a puff.
const LIVES: f32 = 0.28;
const DRAG: f32 = 3.2;

/// How strongly the pipes burnt `ago` seconds ago, and how blue.
fn burnt(ago: f32) -> vec2<f32> {
    var most = vec2<f32>(0.0);
    for (var i = 0; i < 5; i += 1) {
        let b = flames.bursts[i];
        let t = b.x - ago;
        // A short one dies down all its second half; the boost goes on until it's let go.
        let burns = b.z * step(0.0, t) * select(smoothstep(b.y, b.y * 0.55, t), step(t, b.y), b.w > 0.5);
        if (burns > most.x) { most = vec2<f32>(burns, b.w); }
    }
    return most;
}

@vertex
fn vertex(v: Vertex) -> Puff {
    var puff: Puff;
    let side = select(-1.0, 1.0, v.position.x > 0.5);
    let pipe = select(flames.left.xyz, flames.right.xyz, side > 0.0);
    let across = normalize(flames.right.xyz - flames.left.xyz);
    let out = flames.out.xyz + across * flames.out.w * (side - 1.0);
    puff.road = select(0.0, 1.0, v.uv.x > 2.0);
    puff.uv = v.uv;
    if (puff.road > 0.5) {
        puff.uv.x -= 4.0;
        let burns = burnt(0.03);
        puff.strength = burns.x;
        puff.blue = burns.y;
        let corner = u32(side > 0.0) * 4u + u32(puff.uv.y > 0.0) * 2u + u32(puff.uv.x > 0.0);
        puff.position = position_world_to_clip(flames.glow[corner].xyz);
        // As if it were 25 cm nearer, so that a bump in the road between its corners doesn't cut it.
        puff.position.z *= puff.position.w / max(puff.position.w - 0.25, 0.1);
    } else {
        let lives = LIVES * mix(0.55, 1.0, v.position.z);
        let turn = globals.time / lives + v.position.y;
        let age = fract(turn);
        let a = hash(vec2<f32>(floor(turn), v.position.y * 517.0));
        let b = hash(vec2<f32>(v.position.z * 311.0, floor(turn)));
        let t = age * lives;
        let burns = burnt(t);
        // It leaves with the car's own speed and some more; the air stops both. A burst stays in the air
        // that the car drags along, and billows there; the boost's jet is torn away.
        let wind = flames.going.xyz * mix(0.3, 1.0, burns.y);
        let speed = wind + out * mix(5.0, 8.0, a) + across * (b - 0.5) * 1.1 + vec3<f32>(0.0, (fract(a * 7.0) - 0.4) * 1.0, 0.0);
        let at = pipe - wind * t + speed * (1.0 - exp(-DRAG * t)) / DRAG + vec3<f32>(0.0, 1.6 * t * t, 0.0);
        // Seen from the car, which most cameras move along with, it's drawn out along its way.
        let way = speed * exp(-DRAG * t) - wind;
        let billow = mix(0.06, 0.2, sqrt(age)) * mix(0.7, 1.3, b) * smoothstep(1.0, 0.7, age);
        let size = mix(billow, mix(0.045, 0.125, sqrt(age)) * mix(0.8, 1.2, b) * smoothstep(1.0, 0.55, age), burns.y);
        let look = normalize(at - view.world_position);
        let along = way - look * dot(way, look);
        let up = normalize(along + vec3<f32>(0.0, 0.0001, 0.0));
        let right = normalize(cross(look, up));
        let long_ = size + mix(0.004, 0.016, burns.y) * length(along);
        // Fewer and larger ones in a burst, so that it's lumpy.
        puff.strength = burns.x * select(1.0, 0.0, burns.y < 0.5 && v.position.y > 0.5);
        puff.blue = burns.y;
        puff.age = age;
        puff.own = a;
        puff.position = position_world_to_clip(at + right * puff.uv.x * size + up * puff.uv.y * long_);
        // As if it were nearer by as much as it's wide, or the road cuts straight through one that dips
        // into it. Right at the pipe it's small, so it doesn't come through the bumper.
        puff.position.z *= puff.position.w / max(puff.position.w - size, 0.1);
    }
    if (puff.strength < 0.01) { puff.position = vec4<f32>(0.0, 0.0, -1.0, 1.0); }
    return puff;
}

/// Smooth noise, 0 to 1.
fn clouds(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let t = smoothstep(vec2<f32>(0.0), vec2<f32>(1.0), p - i);
    return mix(
        mix(hash(i), hash(i + vec2<f32>(1.0, 0.0)), t.x),
        mix(hash(i + vec2<f32>(0.0, 1.0)), hash(i + vec2<f32>(1.0, 1.0)), t.x),
        t.y,
    );
}

@fragment
fn fragment(in: Puff) -> @location(0) vec4<f32> {
    let far = length(in.uv);
    if (in.road > 0.5) {
        let soft = squared(max(1.0 - far, 0.0));
        return vec4<f32>(exposed(mix(vec3<f32>(1.0, 0.36, 0.09), vec3<f32>(0.34, 0.30, 1.0), in.blue) * soft * in.strength * 0.55), 0.0);
    }
    // Noise eats into it, the more the older it is, and runs along it.
    let q = vec2<f32>(in.uv.x * 2.1, in.uv.y * 1.5 + in.age * 3.0) + in.own * 91.0;
    let n = 0.65 * clouds(q) + 0.35 * clouds(q * 2.3);
    let heat = clamp((1.0 - far) * 1.5 - in.age * 0.55 + (n - 0.5) * (0.5 + 1.3 * in.age), 0.0, 1.0);
    let young = smoothstep(0.02, 0.2, in.age);
    if (in.blue < 0.5) {
        // Only its hot inside hides what's behind it, so that many puffs don't add up to white. The ragged
        // edge just adds its red: that shows all round the flame, but not where puffs lie on each other.
        let there = smoothstep(0.03, 0.22, heat) * min(in.strength, 1.0);
        let hides = smoothstep(0.12, 0.6, heat) * min(in.strength, 1.0);
        // Small bright tongues inside.
        let hot = heat * (0.45 + 1.0 * clouds(q * vec2<f32>(2.6, 1.5) + 17.0));
        let fire = mix(mix(vec3<f32>(0.9, 0.08, 0.01), vec3<f32>(1.7, 0.42, 0.05), smoothstep(0.05, 0.35, hot)), vec3<f32>(2.5, 1.35, 0.38), smoothstep(0.35, 0.9, hot));
        let shown = mix(there * 0.35, 1.0, hides) * there;
        return vec4<f32>(exposed(mix(vec3<f32>(0.16, 0.30, 1.5), fire, young)) * shown, hides * mix(0.2, 0.9, young));
    }
    let cold = mix(vec3<f32>(0.25, 0.06, 0.9), mix(vec3<f32>(0.22, 0.30, 1.9), vec3<f32>(0.9, 1.1, 2.3), smoothstep(0.6, 1.0, heat)), smoothstep(0.05, 0.5, heat));
    return vec4<f32>(exposed(mix(vec3<f32>(0.16, 0.34, 1.5), cold, young) * heat * in.strength * 0.62), 0.0);
}
