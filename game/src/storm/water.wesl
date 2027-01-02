// What the rain does on the road: drops that burst on the asphalt, and spray behind the wheels.
// Nothing is kept from frame to frame: where each one is follows from its number and the time.
// position: its own random numbers, 0 to 1. uv: which corner. uv.x beyond 2 is spray.
import bevy_pbr::render::{forward_io::Vertex, mesh_view_bindings::{view, globals}, view_transformations::position_world_to_clip};
import long_detour::look::light::{exposed, sky_light, hazed, hash, night, lamps, weather, SUN, sun_light};
import long_detour::look::sums::power;

struct Water {
    /// How the car moves, m/s; how much rain, 0 to 1.
    going: vec4<f32>,
    /// How that changes, m/s²; how far along the road the camera is.
    turning: vec4<f32>,
    /// Where each wheel touches the road, and how much it throws up.
    wheels: array<vec4<f32>, 4>,
    /// The road from the camera on, a point every `STEP` metres: its middle, and to its edge.
    middle: array<vec4<f32>, 16>,
    edge: array<vec4<f32>, 16>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<storage, read> water: Water;

const STEP: f32 = 2.0;
const REACH: f32 = 30.0;
/// Seconds that a drop takes to burst, and that spray hangs in the air.
const BURST: f32 = 0.16;
const HANGS: f32 = 0.95;
/// How soon the air stops it, and how much one rag of it hides.
const DRAG: f32 = 2.7;
const STRONG: f32 = 0.17;
const PI: f32 = 3.14159265;
/// Half the car's body, in metres, how high its middle is over the road, and how far from it the
/// spray begins to fade: what's flat would be cut off by the doors along a hard line.
const BODY: vec3<f32> = vec3<f32>(0.80, 0.36, 2.05);
const MIDDLE: f32 = 0.56;
const FADES: f32 = 0.35;
/// Under the body there's no door to cut it: there it may begin right at the tyre.
const UNDER: f32 = 0.10;

struct Drop {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    /// 0 to 1 of its life; how strong; 1 for spray.
    @location(1) age: f32,
    @location(2) strength: f32,
    @location(3) spray: f32,
    @location(4) light: vec3<f32>,
    /// Its own number, another each time it bursts.
    @location(5) @interpolate(flat) own: f32,
    /// Where it's drawn, from the middle of the car's body: to its right, up, and ahead.
    @location(6) beside: vec3<f32>,
}

/// `turned`: a rag of spray lies any way round, and keeps turning. Radians.
struct Placed { turned: f32, at: vec3<f32>, wide: f32, high: f32, age: f32, strength: f32, own: f32 }

/// Each time it comes round it bursts somewhere else, and stays there while it does.
fn burst(seed: vec3<f32>) -> Placed {
    let turn = globals.time / BURST + seed.x * 7.0;
    let age = fract(turn);
    let place = vec2<f32>(hash(vec2<f32>(floor(turn), seed.y * 911.0)), hash(vec2<f32>(seed.z * 733.0, floor(turn))));
    let ahead = fract(place.x - water.turning.w / REACH) * REACH;
    let i = min(u32(ahead / STEP), 14u);
    let t = ahead / STEP - f32(i);
    let at = mix(water.middle[i].xyz, water.middle[i + 1u].xyz, t)
        + mix(water.edge[i].xyz, water.edge[i + 1u].xyz, t) * (place.y * 2.0 - 1.0);
    let size = (0.025 + 0.045 * sqrt(age)) * (0.65 + 0.7 * place.y);
    let falls = step(seed.y, water.going.w);
    return Placed(0.0, at, size, size * 2.0, age, falls * (1.0 - age) * (1.0 - smoothstep(18.0, REACH, ahead)), place.x);
}

/// A rag of water that left the back of its tyre a moment ago, where the tyre was then. At first it flies
/// along with the car; the air stops it, and it's left behind.
fn spray(seed: vec3<f32>, wheel: vec4<f32>) -> Placed {
    let hangs = mix(0.5, HANGS, seed.z);
    let turn = globals.time / hangs + seed.x;
    let age = fract(turn);
    let round_ = floor(turn);
    let a = hash(vec2<f32>(round_, seed.y * 517.0));
    let b = hash(vec2<f32>(seed.y * 311.0, round_));
    let c = hash(vec2<f32>(round_ * 0.37, seed.z * 419.0));
    let t = age * hangs;
    let was = wheel.xyz - water.going.xyz * t + 0.5 * water.turning.xyz * t * t;

    let side = normalize(water.wheels[1].xyz - water.wheels[0].xyz);
    let axle = 0.5 * (water.wheels[2].xyz + water.wheels[3].xyz);
    let along = normalize(water.going.xyz + vec3<f32>(0.001, 0.0, 0.0));
    let flies = water.going.xyz * mix(0.55, 0.8, a) - along * mix(0.5, 2.5, c) + side * (b - 0.5) * 3.2 + vec3<f32>(0.0, mix(0.2, 1.3, c * b + 0.3 * a), 0.0);
    let size = mix(0.16, mix(0.45, 0.85, b), 1.0 - (1.0 - age) * (1.0 - age));
    let at = was - along * 0.22 + side * (a - 0.5) * 0.22 + flies * (1.0 - exp(-DRAG * t)) / DRAG
        + vec3<f32>(0.0, 0.03 + size * 0.45 - 0.5 * t * t, 0.0);

    // Not in the driver's eyes, and not on the car's back: there it would lie as a grey patch.
    let clear = clamp((distance(at, view.world_position) - 0.6) / 1.2, 0.0, 1.0);
    let left = smoothstep(0.10, 0.35, dot(axle - at, along));
    let fade = smoothstep(0.0, 0.04, age) * power(1.0 - age, 2.2) * left * clear;
    // On a road that's only damp there are fewer, not fainter: each costs as much to paint. They're
    // large, so half of them do.
    let some = step(fract(seed.x * 13.7 + seed.y * 91.0), wheel.w * 0.55);
    // Most of it is thin, and here and there a tyre throws up a thick one.
    let thick = 0.7 + 1.5 * c * c * c;
    // The oldest are the largest, and cost the most to paint: what's nearly too thin to see fades out whole.
    let strength = max(some * STRONG * thick * sqrt(wheel.w) * fade - 0.006, 0.0);
    return Placed((a + age * (c - 0.5) * 0.35) * 2.0 * PI, at, size, size * 2.0, age, strength, a);
}

@vertex
fn vertex(v: Vertex) -> Drop {
    var out: Drop;
    let sprays = v.uv.x > 2.0;
    var corner = v.uv;
    var p: Placed;
    if (sprays) {
        corner.x -= 4.0;
        // Its wheel is in the height of its normal.
        p = spray(v.position, water.wheels[u32(v.normal.y + 0.5)]);
    } else {
        p = burst(v.position);
    }
    var right = view.world_from_view[0].xyz;
    var up = select(vec3<f32>(0.0, 1.0, 0.0), view.world_from_view[1].xyz, sprays);
    if (sprays) {
        let first = right * cos(p.turned) + up * sin(p.turned);
        up = up * cos(p.turned) - right * sin(p.turned);
        right = first;
    }
    let raised = select(corner.y, corner.y - 0.5, sprays);
    let world = p.at + right * corner.x * p.wide + up * raised * p.high;
    // Spray is flat, and a wheel or a rail in it would cut it along a hard line. So it's drawn in
    // front of that, nearer by its own radius, and as much smaller: on the screen it's the same.
    let nearer = select(0.0, min(p.wide / distance(p.at, view.world_position), 0.5), sprays);
    let drawn = mix(world, view.world_position, nearer);
    out.position = position_world_to_clip(drawn);
    out.uv = corner;
    out.age = p.age;
    out.own = p.own;
    out.strength = p.strength;
    out.spray = select(0.0, 1.0, sprays);
    // By night the sky gives next to nothing: then water shows where the headlights reach it, and red
    // close behind the car.
    let car = 0.25 * (water.wheels[0].xyz + water.wheels[1].xyz + water.wheels[2].xyz + water.wheels[3].xyz);
    let back = 0.5 * (water.wheels[2].xyz + water.wheels[3].xyz);
    let ahead = normalize(car - back);
    let side = normalize(water.wheels[1].xyz - water.wheels[0].xyz);
    let off = drawn - car;
    out.beside = vec3<f32>(dot(off, side), dot(off, cross(side, ahead)) - MIDDLE, dot(off, ahead));
    let dark = smoothstep(0.3, 0.7, night());
    let behind = 1.0 / (1.0 + 1.6 * dot(world - back, world - back));
    // Drops have no side that's turned away: lit as what faces the lamp is.
    let lit = lamps(world, normalize(weather.lamps[0].place - world));
    let own = lit + mix(vec3<f32>(0.16, 0.015, 0.02), vec3<f32>(0.060, 0.005, 0.003), dark) * behind;
    // Fine drops send most of the light on the way it was going: towards the sun they glow.
    let towards = max(dot(normalize(world - view.world_position), SUN), 0.0);
    let glow = select(0.0, 0.03 + 0.22 * power(towards, 6.0), sprays);
    out.light = exposed(hazed(select(0.62, 0.40, sprays) * sky_light(vec3<f32>(0.0, 1.0, 0.0)) + own + sun_light() * glow / 1.6, world));
    // Too faint to see: not drawn at all.
    if (p.strength < select(0.01, 0.004, sprays)) { out.position = vec4<f32>(0.0, 0.0, -1.0, 1.0); }
    return out;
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

/// A rag of water in the air: torn at its edge, thick here and thin there, and more so as it gets older.
fn rag(p: vec2<f32>, own: f32, age: f32) -> f32 {
    let q = p * 1.5 + vec2<f32>(own * 97.0, own * 53.0);
    let bent = vec2<f32>(clouds(q + 3.1), clouds(q + 17.7)) - 0.5;
    let n = 0.5 * clouds(q * 1.4 + bent * 1.8) + 0.3 * clouds(q * 3.1 + bent * 2.5) + 0.2 * clouds(q * 6.7);
    let far = length(p);
    let torn = smoothstep(-0.20, 1.05, 0.66 - far * 0.75 + (n - 0.5) * 1.5 - age * 0.12);
    return torn * smoothstep(1.0, 0.25, far) * (0.35 + 0.95 * n);
}

@fragment
fn fragment(in: Drop) -> @location(0) vec4<f32> {
    let x = in.uv.x;
    // A ring that spreads on the wet road, and up to four droplets thrown up from it, no two alike.
    let across = vec2<f32>(x, (in.uv.y - 0.16) * 6.5) / (0.25 + 0.65 * in.age);
    var splash = smoothstep(0.35, 0.0, abs(length(across) - 0.9)) * (0.3 + 0.5 * hash(vec2<f32>(in.own * 613.0, 9.0)));
    for (var k = 0.0; k < 3.5; k += 1.0) {
        let a = hash(vec2<f32>(in.own * 911.0, k));
        let b = hash(vec2<f32>(k + 5.0, in.own * 733.0));
        // It leaves a little later than the ring, and some don't leave at all.
        let t = in.age * (1.0 + 0.5 * b) - 0.3 * a;
        let up = 0.14 + (1.2 + 2.2 * b) * t * (1.0 - t);
        let off = vec2<f32>(x - (a - 0.5) * (0.3 + 1.7 * in.age), in.uv.y - up);
        splash = max(splash, smoothstep(0.07 + 0.07 * b, 0.03, length(off)) * step(0.4, fract(a * 7.0 + b)) * step(0.0, t));
    }
    let p = vec2<f32>(x, in.uv.y * 2.0 - 1.0);
    let shape = mix(splash * 0.6, rag(p, in.own, in.age), in.spray);
    let out = max(abs(in.beside) - BODY, vec3<f32>(0.0)) / vec3<f32>(FADES, select(FADES, UNDER, in.beside.y < 0.0), FADES);
    let clear = select(1.0, smoothstep(0.0, 1.0, length(out)), in.spray > 0.5);
    return vec4<f32>(in.light * mix(1.7, 1.1, in.spray), clamp(shape * in.strength * clear, 0.0, 1.0));
}
