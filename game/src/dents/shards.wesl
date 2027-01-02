// Bits of a broken lamp, and leaves off a bush. Nothing is kept from frame to frame: each flies in a parabola from where
// the lamp was, slides a little where it lands, and lies there.
// position and normal: its own random numbers, 0 to 1. uv: which corner, and one number more.
import bevy_pbr::render::{forward_io::{Vertex, decompress_vertex}, mesh_view_bindings::{view, globals}, view_transformations::position_world_to_clip};
import long_detour::look::light::{PI, exposed, sky_light, sun_light, lamps, hazed};
import long_detour::look::sums::power;

struct Thrown {
    /// Where the lamp was; when it broke, in seconds.
    began: vec4<f32>,
    /// How it moved, m/s; 0 for clear glass, 1 for red, 2 for leaves, 3 for drops of water.
    going: vec4<f32>,
    /// The ground's normal where it lands; 0 if nothing has broken yet.
    up: vec4<f32>,
    /// A point of that ground; which throw it is.
    floor: vec4<f32>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> thrown: Thrown;

struct Bit {
    @builtin(position) position: vec4<f32>,
    @location(0) light: vec3<f32>,
    /// Where in a leaf, in its own size: it's cut out of its triangle. 0 for glass, and
    /// 10 more for a drop.
    @location(1) leaf: vec2<f32>,
}

fn turned(v: vec3<f32>, axis: vec3<f32>, angle: f32) -> vec3<f32> {
    return v * cos(angle) + cross(axis, v) * sin(angle) + axis * dot(axis, v) * (1.0 - cos(angle));
}

/// The air slows a leaf at once; then it flutters down at a walking pace, and is gone after a while.
fn leaf(a: vec3<f32>, b: vec3<f32>, corner: vec2<f32>, age: f32) -> Bit {
    const SLOWS: f32 = 2.4;
    let up = thrown.up.xyz;
    let sinks = 0.7 + 0.7 * b.z;
    let start = thrown.began.xyz + a * 1.1;
    let speed = thrown.going.xyz * (0.25 + 1.1 * b.x) + vec3<f32>(a.x * 5.0, b.y * 2.5, a.z * 5.0);
    let high = max(dot(up, start - thrown.floor.xyz), 0.0);
    let lands = (high + (speed.y + sinks) / SLOWS) / sinks;
    let t = min(age, lands);
    let far = (1.0 - exp(-SLOWS * t)) / SLOWS;
    let sway = sin(t * (4.0 + 4.0 * b.y) + b.x * 6.28) * 0.09 * min(t, 1.0);
    var at = start + speed * far + vec3<f32>(sway, sinks * (far - t), sway * a.z * 2.0);
    // Never under the ground, wherever that slopes to.
    at += up * max(0.012 - dot(up, at - thrown.floor.xyz), 0.0);
    let axis = normalize(a + vec3<f32>(0.01, 0.02, 0.01));
    let normal = select(turned(vec3<f32>(0.0, 1.0, 0.0), axis, t * (3.0 + 9.0 * b.y)), normalize(up + a * 0.6), age >= lands);
    let right = normalize(cross(normal, vec3<f32>(0.3, 0.1, 0.95)));
    let own = vec2<f32>(cos(corner.x * 2.0944), sin(corner.x * 2.0944));
    // One right before the eye would fill half the picture.
    let near = smoothstep(0.9, 2.2, distance(at, view.world_position));
    let size = (0.030 + 0.030 * b.z) * (1.0 - smoothstep(14.0, 18.0, age)) * near;
    let turn = corner.y * 6.28;
    let long = right * cos(turn) + cross(right, normal) * sin(turn);
    let world = at + (long * own.x + cross(long, normal) * own.y) * size;
    let sun = abs(dot(normal, vec3<f32>(-0.56651, 0.15643, -0.80907)));
    let light = sky_light(normal) + sun_light() / PI * (0.3 + 0.7 * sun) + lamps(world, normal);
    let colour = mix(vec3<f32>(0.075, 0.115, 0.025), vec3<f32>(0.17, 0.14, 0.04), b.x) * (0.6 + 0.8 * b.y);
    return Bit(position_world_to_clip(world), exposed(hazed(light * colour, world)), own);
}

/// Drops fly up and fall back; each is drawn as long as it's fast.
fn drop(a: vec3<f32>, b: vec3<f32>, corner: vec2<f32>, age: f32) -> Bit {
    let start = thrown.began.xyz + a * vec3<f32>(1.0, 0.2, 1.0);
    let speed = thrown.going.xyz * (0.25 + 1.0 * b.x) + vec3<f32>(a.x * 3.5, b.y * 2.0, a.z * 3.5);
    let at = start + speed * age - vec3<f32>(0.0, 4.905 * age * age, 0.0);
    let falls = speed - vec3<f32>(0.0, 9.81 * age, 0.0);
    let to = normalize(view.world_position - at);
    let long = normalize(falls + vec3<f32>(0.0, 0.001, 0.0));
    let wide = normalize(cross(long, to) + vec3<f32>(0.0001, 0.0, 0.0));
    let near = smoothstep(0.9, 2.2, distance(at, view.world_position));
    // Gone once it's back in the lake.
    let size = (0.014 + 0.042 * b.z * b.z) * near * step(thrown.floor.y - 0.05, at.y);
    let own = vec2<f32>(cos(corner.x * 2.0944), sin(corner.x * 2.0944));
    let world = at + (long * own.x * (1.0 + 0.16 * length(falls)) + wide * own.y) * size;
    // White against the light, and it glitters.
    let glint = power(max(dot(-to, vec3<f32>(-0.56651, 0.15643, -0.80907)), 0.0), 6.0);
    let light = sky_light(vec3<f32>(0.0, 1.0, 0.0)) * 0.75 + sun_light() / PI * (0.35 + 1.6 * glint) + lamps(world, to);
    return Bit(position_world_to_clip(world), exposed(hazed(light, world)), own + 10.0);
}

@vertex
fn vertex(packed: Vertex) -> Bit {
    var out: Bit;
    let v = decompress_vertex(packed, packed.instance_index);
    let a = v.position - 0.5;
    let b = v.normal;
    // The clock starts again after an hour.
    let age = globals.time - thrown.began.w;
    if (thrown.up.w == 0.0 || age < 0.0) {
        out.position = vec4<f32>(0.0, 0.0, -1.0, 1.0);
        return out;
    }
    if (thrown.going.w > 2.5) {
        return drop(a, b, v.uv.xy, age);
    }
    if (thrown.going.w > 1.5) {
        return leaf(a, b, v.uv.xy, age);
    }
    let up = thrown.up.xyz;
    let start = thrown.began.xyz + a * 0.14;
    let speed = thrown.going.xyz * (0.5 + 0.7 * b.x) + vec3<f32>(a.x * 4.0, 0.4 + b.y * 2.6, a.z * 4.0);
    // When it meets the ground.
    let high = max(dot(up, start - thrown.floor.xyz), 0.0);
    let rise = dot(up, speed);
    let g = 9.81 * up.y;
    let lands = (rise + sqrt(rise * rise + 2.0 * g * high)) / g;
    let t = min(age, lands);
    let slid = 1.0 - exp(-7.0 * max(age - lands, 0.0));
    let along = speed - up * rise;
    var at = start + speed * t - vec3<f32>(0.0, 4.905 * t * t, 0.0) + along * slid * 0.05;
    at += up * (0.004 + 0.004 * b.z);
    // It tumbles in the air and lies nearly flat on the road.
    let axis = normalize(a + vec3<f32>(0.01, 0.02, 0.01));
    let lying = age >= lands;
    let tilt = normalize(up + a * 0.35);
    let normal = select(turned(vec3<f32>(0.0, 1.0, 0.0), axis, t * (8.0 + 22.0 * b.y)), tilt, lying);
    let right = normalize(cross(normal, vec3<f32>(0.3, 0.1, 0.95)));
    let ahead = cross(right, normal);
    let angle = v.uv.x * 2.1 + v.uv.y * 6.28;
    let size = 0.014 + 0.026 * b.z * b.z;
    let world = at + (right * cos(angle) + ahead * sin(angle)) * size;
    // Glass is dark until it catches a light.
    let to = normalize(view.world_position - world);
    let n = select(-normal, normal, dot(normal, to) > 0.0);
    let glint = power(max(dot(n, normalize(to + vec3<f32>(-0.56651, 0.15643, -0.80907))), 0.0), 24.0);
    let light = sky_light(n) * 0.55 + sun_light() * glint * 1.5 + lamps(world, n) * 0.8;
    let colour = select(vec3<f32>(0.85, 0.92, 0.95), vec3<f32>(0.75, 0.06, 0.04), thrown.going.w > 0.5);
    out.light = exposed(hazed(light * colour, world));
    out.position = position_world_to_clip(world);
    out.leaf = vec2<f32>(0.0);
    return out;
}

@fragment
fn fragment(in: Bit) -> @location(0) vec4<f32> {
    if (in.leaf.x > 5.0) {
        // Round, as long as its triangle is.
        if (length(in.leaf - 10.0) > 0.5) { discard; }
        return vec4<f32>(in.light, 1.0);
    }
    // Pointed at both ends, with a paler rib down the middle.
    let along = (in.leaf.x - 0.15) / 0.65;
    let wide = 0.27 * (1.0 - along * along);
    if (abs(in.leaf.y) > wide && any(in.leaf != vec2<f32>(0.0))) { discard; }
    let rib = select(1.0, mix(1.35, 0.9, smoothstep(0.0, 0.05, abs(in.leaf.y))), any(in.leaf != vec2<f32>(0.0)));
    return vec4<f32>(in.light * rib, 1.0);
}
