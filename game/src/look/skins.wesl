// The photographs of the ground, and how they are laid over each other: for ground.wesl and track.wesl.
import long_detour::look::light::hash;
import long_detour::look::sums::power;
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var colours: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var colours_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var bumps: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var bumps_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var mirror: texture_2d<f32>;

const ASPHALT: i32 = 0;
const WORN: i32 = 1;
const GRASS: i32 = 2;
const GRAVEL: i32 = 3;
const ROCK: i32 = 4;
const LITTER: i32 = 5;

/// Further than any goes: a layer past the end is the last one. How many there are depends on the roads.
const LAST: i32 = 15;

/// Soft noise, one blotch per unit, from the last layer.
fn noise(p: vec2<f32>) -> f32 {
    return textureSampleLevel(colours, colours_sampler, p / 64.0, LAST, 0.0).a;
}

struct Skin { c: vec3<f32>, h: f32, n: vec2<f32>, r: f32 }

fn skin(layer: i32, uv: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, k: f32) -> Skin {
    let c = textureSampleGrad(colours, colours_sampler, uv * k, layer, dx * k, dy * k);
    let b = textureSampleGrad(bumps, bumps_sampler, uv * k, layer, dx * k, dy * k);
    return Skin(c.rgb, c.a, b.xy * 2.0 - 1.0, b.z);
}

fn blend(a: Skin, b: Skin, t: f32) -> Skin {
    return Skin(mix(a.c, b.c, t), mix(a.h, b.h, t), mix(a.n, b.n, t), mix(a.r, b.r, t));
}

/// `t` pushed towards 0 or 1 by which of the two stands higher, so gravel lies between grass.
fn raised(t: f32, a: f32, b: f32) -> f32 {
    return smoothstep(0.32, 0.68, t + (b - a) * 0.45 * (1.0 - abs(t * 2.0 - 1.0)));
}

/// How much the noise falls from `p` to `step` further on, each way.
fn slope(p: vec2<f32>, step: f32) -> vec2<f32> {
    return noise(p) - vec2<f32>(noise(p + vec2<f32>(step, 0.0)), noise(p + vec2<f32>(0.0, step)));
}

/// How the water slopes where drops fall into it: rings that run out and die, each in a square of
/// its own and a new one every second or so. `many`: in how many of the squares one falls.
fn rings(p: vec2<f32>, many: f32, fade: f32, now: f32) -> vec2<f32> {
    var sum = vec2<f32>(0.0);
    let q = p * 3.2;
    for (var i = 0; i < 9; i++) {
        let cell = floor(q) + vec2<f32>(f32(i % 3) - 1.0, f32(i / 3) - 1.0);
        let time = now * 0.9 + hash(cell + 17.0);
        let turn = floor(time);
        let drop = hash(cell + turn * 7.3) / many;
        if (drop > 1.0) { continue; }
        let age = time - turn;
        let away = q - cell - vec2<f32>(hash(cell + turn * 3.1), hash(cell + turn * 5.7 + 41.0));
        let far = length(away);
        let behind = far - age * 1.25;
        sum += away / max(far, 0.02) * sin(behind * 44.0) * exp(-behind * behind * 90.0) * power(1.0 - age, fade) * (1.0 - 0.8 * drop);
    }
    return sum;
}
