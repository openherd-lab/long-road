// The evening's light, for everything we draw ourselves: sun, sky light, haze.
// 1.0 is about the brightness of the sky overhead times two; `exposed` turns it into the picture's units.
import bevy_pbr::render::{mesh_view_bindings::{view, lights}, shadows::fetch_directional_shadow};
import long_detour::look::sums::{power3, squared};

const SUN: vec3<f32> = vec3<f32>(-0.56651, 0.15643, -0.80907);
const PI: f32 = 3.14159265;
/// Where the shadow maps end, and the shadows worked out beforehand take over.
fn shadows_end() -> f32 {
    let sun = &lights.directional_lights[0];
    // A camera without any, like the one for the lake's mirror, has only those: its maps end at 0.
    if ((*sun).num_cascades == 0u) { return 0.001; }
    return max((*sun).cascades[(*sun).num_cascades - 1u].far_bound * 0.975, 0.001);
}

fn exposed(c: vec3<f32>) -> vec3<f32> { return c * view.exposure * 800.0; }

/// The weather, as weather.rs sends it to every material of ours. `car`: where yours stands on the
/// ground, and how many metres of plants behind it are still bent; `ahead`: which way it points, and
/// how white the lake is round it. `ring`: where
/// something fell into it, how far the waves have run from there, and how high they are. `struck`: where the tree
/// stands that was run into, and how far it leans now. `eye`: where the picture on the screen is seen from, also in a
/// mirror; and how much further than in the normal setting plants have all their leaves. `mirror`: the
/// plane that mirrors what stands on it: how high it lies, 1 for water or 2 for the wet road, up to 2.99 while it comes up (0 none), and its normal's x and z.
/// `day`: how much of a dull midday the clouds are; and as its z, over how many metres a tree becomes its far picture.
struct Lamp { place: vec3<f32>, reach: f32, ahead: vec3<f32>, scale: f32, colour: vec3<f32>, offset: f32 }
struct Weather { night: f32, cloud: f32, wet: f32, flash: f32, lamps: array<Lamp, 2>, car: vec4<f32>, ahead: vec4<f32>, ring: vec4<f32>, struck: vec4<f32>, eye: vec4<f32>, mirror: vec4<f32>, day: vec4<f32> }
@group(constants::MATERIAL_BIND_GROUP) @binding(20) var<uniform> weather: Weather;

/// 0 the low sun, 0.4 it has just gone, 0.65 blue dusk, 1 night with a moon.
fn night() -> f32 { return weather.night; }
/// 0 a fair evening, 1 a storm overhead.
fn cloud() -> f32 { return weather.cloud; }
/// 0 clouds of a storm in the evening, 1 thin even ones at midday: `Weather::dull`.
fn dull() -> f32 { return weather.day.x; }
/// How far that sky is turned, radians round Y: `TheRoad::sky_turned`.
fn dull_turned() -> f32 { return weather.day.y; }
/// How much more light comes through those.
fn through() -> f32 { return 1.0 + 3.0 * dull(); }
/// What stands under such clouds gets more light than they seem to have: as bright as that they'd be white
/// in the picture. Measured beside Project Endurance. GIVEN in tools/grey_sky.py is the same for the cars.
fn given() -> f32 { return 1.0 + 1.1 * dull(); }
/// How wet everything is.
fn wet() -> f32 { return weather.wet; }
/// Lightning, 1 at its brightest.
fn flash() -> f32 { return weather.flash; }

/// The light from `SUN`: the sun's, and late at night the moon's, which stands over the same spot.
fn sun_light() -> vec3<f32> {
    let n = night();
    let open = 1.0 - cloud();
    let low = smoothstep(0.0, 0.4, n);
    let sun = vec3<f32>(8.6, 4.9, 2.05) * mix(vec3<f32>(1.0), vec3<f32>(0.75, 0.36, 0.16), low) * (1.0 - smoothstep(0.15, 0.42, n));
    let moon = vec3<f32>(0.26, 0.36, 0.56) * smoothstep(0.62, 0.95, n);
    return (sun + moon) * open * open;
}

/// How much is left of the light the evening's air and sky give, by colour.
fn left() -> vec3<f32> { return exp(night() * vec3<f32>(-4.1, -3.5, -2.75)); }

fn lightning() -> vec3<f32> { return vec3<f32>(1.5, 1.75, 2.3) * flash(); }

/// What the car's lamps give a surface at `p` facing `n`.
fn lamps(p: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    var sum = vec3<f32>(0.0);
    for (var i = 0; i < 2; i++) {
        let lamp = weather.lamps[i];
        if (lamp.reach == 0.0) { break; }
        let to = lamp.place - p;
        let square = max(dot(to, to), 0.05);
        let L = to / sqrt(square);
        let cone = clamp(dot(-lamp.ahead, L) * lamp.scale + lamp.offset, 0.0, 1.0);
        let far = clamp(1.0 - squared(square * lamp.reach), 0.0, 1.0);
        sum += lamp.colour * (cone * cone * far * far / square * max(dot(n, L), 0.0));
    }
    return sum / PI;
}

/// Lit windows on the far shore, in direction `az`: how bright, how high above the water, how yellow.
fn windows(az: f32) -> vec3<f32> {
    let cell = floor(az * 260.0);
    // They stand together, as houses do.
    let village = smoothstep(0.60, 0.80, noise(vec2<f32>(az * 9.0, 4.0)));
    let one = hash(vec2<f32>(cell, 71.0));
    let near = abs(fract(az * 260.0) - 0.5);
    return vec3<f32>(step(1.0 - 0.62 * village, one) * smoothstep(0.30, 0.10, near) * smoothstep(0.35, 0.6, weather.night) * (1.0 - 0.8 * weather.cloud),
        0.0025 + 0.011 * hash(vec2<f32>(cell, 23.0)), hash(vec2<f32>(cell, 5.0)));
}

fn hash(p: vec2<f32>) -> f32 {
    var q = fract(vec3<f32>(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(hash(i), hash(i + vec2<f32>(1.0, 0.0)), u.x),
        mix(hash(i + vec2<f32>(0.0, 1.0)), hash(i + vec2<f32>(1.0, 1.0)), u.x), u.y);
}

/// The hazy air low in direction `d`: brighter and warmer the nearer to the sun.
fn horizon(d: vec3<f32>) -> vec3<f32> {
    let away = acos(clamp(dot(d, SUN), -1.0, 1.0));
    let warm = exp(night() * vec3<f32>(-6.0, -7.6, -8.0));
    let fair = vec3<f32>(0.300, 0.285, 0.330) * left()
        + (vec3<f32>(2.05, 1.32, 0.70) * exp(-away * 2.1) + vec3<f32>(6.0, 3.3, 1.1) * exp(-away * 8.0)) * warm;
    return mix(fair, mix(vec3<f32>(0.125, 0.140, 0.160), vec3<f32>(0.315, 0.333, 0.360), dull()) * through() * left() + min(fair, vec3<f32>(0.6)) * 0.05, cloud()) + lightning() * 0.5;
}

/// What the sky gives a surface facing `n`, already averaged.
fn sky_light(n: vec3<f32>) -> vec3<f32> {
    let towards = 0.5 + 0.5 * dot(n, normalize(vec3<f32>(SUN.x, 0.0, SUN.z)));
    let side = mix(vec3<f32>(0.27, 0.28, 0.35), vec3<f32>(0.80, 0.64, 0.52), towards);
    let up = vec3<f32>(0.48, 0.52, 0.66);
    let down = vec3<f32>(0.25, 0.19, 0.12);
    let y = n.y * n.y;
    let fair = mix(side, select(down, up, n.y > 0.0), y) * left();
    let grey = vec3<f32>(0.175, 0.200, 0.235) * (0.62 + 0.38 * n.y) * through() * given() * left();
    return mix(fair, grey, cloud()) + lightning() * (0.6 + 0.4 * n.y);
}

/// How much sun gets here, 0 to 1. `far` is the answer worked out beforehand, for beyond the shadow map.
fn sunshine(p: vec4<f32>, n: vec3<f32>, frag: vec2<f32>, far: f32) -> f32 {
    // Under closed clouds there's no sun to be shaded from.
    if (cloud() >= 0.999) { return far; }
    let m = view.view_from_world;
    let z = dot(vec4<f32>(m[0].z, m[1].z, m[2].z, m[3].z), p);
    let end = shadows_end();
    let t = smoothstep(end * 0.72, end * 0.97, -z);
    if (t >= 1.0) { return far; }
    return mix(fetch_directional_shadow(0u, p, n, z, frag), far, t);
}

/// The same with a soft edge, for the ground: four looks, spread the way a low sun stretches shadows.
/// `end` is where the baked shade takes over.
fn soft_sunshine(p: vec4<f32>, n: vec3<f32>, frag: vec2<f32>, far: f32, end: f32) -> f32 {
    // Under closed clouds there's no sun to be shaded from.
    if (cloud() >= 0.999) { return far; }
    let m = view.view_from_world;
    let z = dot(vec4<f32>(m[0].z, m[1].z, m[2].z, m[3].z), p);
    let t = smoothstep(end * 0.72, end * 0.97, -z);
    if (t >= 1.0) { return far; }
    // Plants further off are pictures that cast no shadow: what was worked out beforehand makes up for it.
    let woods = mix(1.0, far, smoothstep(0.7, 0.97, -z / (50.0 * weather.eye.w)));
    // Further off an edge is finer than a pixel, and one look will do.
    if (-z > 32.0) { return mix(fetch_directional_shadow(0u, p, n, z, frag) * woods, far, t); }
    let along = vec3<f32>(-0.5736, 0.0, -0.8191);
    let across = vec3<f32>(0.8191, 0.0, -0.5736);
    var sum = 0.0;
    for (var i = 0; i < 4; i++) {
        let f = f32(i) - 1.5;
        let g = f32((i * 2) % 4 + i / 2) - 1.5;
        sum += fetch_directional_shadow(0u, p + vec4<f32>(along * f * 0.16 + across * g * 0.026, 0.0), n, z, frag);
    }
    return mix(sum * 0.25 * woods, far, t);
}

/// The air between us and `p`: its own light, and how much of what's behind it comes through.
fn haze(p: vec3<f32>) -> vec4<f32> {
    let v = p - view.world_position;
    let d = length(v);
    // Thicker low down, over the lake.
    let low = clamp(1.25 - (p.y + view.world_position.y) * 0.5 * 0.006, 0.45, 1.5);
    // On a grey day the near is clear and black stays black; the rain hangs in the distance.
    let grey = 0.45 + 0.85 * max(1.0 - 70.0 / max(d, 1.0), 0.0);
    let clear = exp(-d * 0.00098 * low * mix(1.0 + 3.2 * cloud() * cloud(), grey, dull()));
    // Blue is lost first.
    let loss = power3(vec3<f32>(clear), vec3<f32>(0.87, 1.0, 1.22));
    // Rain is greyer than the clouds it falls from.
    let rain = mix(vec3<f32>(1.0), vec3<f32>(1.12, 1.0, 0.86), dull());
    return vec4<f32>(horizon(v / max(d, 0.01)) * rain * 0.86 * (1.0 - loss), clear);
}

fn hazed(c: vec3<f32>, p: vec3<f32>) -> vec3<f32> {
    let air = haze(p);
    return c * air.a + air.rgb;
}
