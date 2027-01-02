// What stands round your car, for what mirrors it: see surroundings.rs.
import long_detour::look::bent::bent;

/// Two cubes, and which side of which is how old says `bent.sides`.
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var round_it: texture_cube_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var round_it_sampler: sampler;

/// Whether there's a picture of it: not in the low setting, nor in the first few frames.
fn is_seen() -> bool {
    return dot(bent.dirt.zw, bent.dirt.zw) > 0.5;
}

/// The road in one's own headlamps is so bright that it would run along every edge as a row of dots.
const LIT_ROAD: f32 = 0.25;

/// The middle of the cube is so high over the road, metres, and about so far to both sides of the car
/// stands what it mirrors: trees, rails and banks. Further than FAR the metres it has come don't matter.
const HIGH: f32 = 0.9;
const BESIDE: f32 = 9.0;
const FAR: f32 = 120.0;

/// Right below is the car's own shade, and there's no picture of that.
fn not_below(way: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(way.x, max(way.y, -0.85 * max(abs(way.x), abs(way.z))), way.z);
}

/// The world's direction `r` as the cube has it.
fn in_cube(r: vec3<f32>) -> vec3<f32> {
    return not_below(vec3<f32>(r.xy, -r.z));
}

/// On which side of a cube `way` is looked up.
fn side_of(way: vec3<f32>) -> u32 {
    let a = abs(way);
    if (a.x >= a.y && a.x >= a.z) { return select(0u, 1u, way.x < 0.0); }
    if (a.y >= a.z) { return select(2u, 3u, way.y < 0.0); }
    return select(4u, 5u, way.z < 0.0);
}

/// How far off what stands in direction `way` is, metres: the road, or what's beside it.
fn off(way: vec3<f32>) -> f32 {
    let ahead = bent.dirt.zw;
    let aside = abs(dot(way.xz, vec2<f32>(-ahead.y, -ahead.x)));
    return min(FAR, min(BESIDE / max(aside, 0.01), HIGH / max(-way.y, 0.001)));
}

/// Where to look for the same thing in an older picture, and how much of that is seen.
struct Place { way: vec3<f32>, much: f32 }

fn place(way: vec3<f32>, there: vec3<f32>, cube: u32) -> Place {
    let side = side_of(way);
    let come = bent.sides[cube * 6u + side];
    var old = not_below(there + come.xyz * vec3<f32>(1.0, 1.0, -1.0));
    // It may have been on another side then, and that was drawn from elsewhere.
    let other = side_of(old);
    if (other != side) {
        let come = bent.sides[cube * 6u + other];
        old = not_below(there + come.xyz * vec3<f32>(1.0, 1.0, -1.0));
        return Place(normalize(old), come.w);
    }
    return Place(normalize(old), come.w);
}

fn look_in(way: vec3<f32>, cube: u32) -> vec4<f32> {
    let there = textureSampleLevel(round_it, round_it_sampler, way, cube, 0.0);
    let most = max(there.r, max(there.g, there.b));
    let allowed = mix(LIT_ROAD, 1000.0, smoothstep(-0.12, 0.0, way.y / max(length(way), 0.001)));
    return vec4<f32>(there.rgb * min(1.0, allowed / max(most, 0.001)), there.a);
}

/// What was there in both pictures. `aside`: a little beside `way`, on each of them.
fn look(way: vec3<f32>, aside: vec3<f32>) -> vec4<f32> {
    let there = way * off(way);
    let one = place(way, there, 0u);
    let two = place(way, there, 1u);
    return mix(look_in(one.way + aside, 0u), look_in(two.way + aside, 1u), two.much / max(one.much + two.much, 0.001));
}

/// Five evenly round a small circle of ways.
fn five(way: vec3<f32>, a: vec3<f32>, b: vec3<f32>, cube: u32) -> vec4<f32> {
    return 0.2 * (look_in(way + a, cube) + look_in(way + a * 0.309 + b * 0.951, cube) + look_in(way + a * 0.309 - b * 0.951, cube)
        + look_in(way - a * 0.809 + b * 0.588, cube) + look_in(way - a * 0.809 - b * 0.588, cube));
}

/// What stands in direction `r`, lit, hazed and exposed, times how much of it there is; and that, 0
/// to 1. The rest is sky. `over`: how `r` turns from one pixel to the next, where it does so most.
/// Where metal curves a lot, all of that arc falls into one pixel, and a few looks would flicker.
fn seen(r: vec3<f32>, over: vec3<f32>) -> vec4<f32> {
    let way = normalize(in_cube(r));
    let arc = length(over);
    // Half a pixel of the cube to all sides, so that those don't show.
    let a = normalize(cross(way, select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(1.0, 0.0, 0.0), abs(way.y) > 0.9))) * 0.008;
    let b = cross(way, a);
    var there = vec4<f32>(0.0);
    if (arc < 0.03) {
        let at = way * off(way);
        let one = place(way, at, 0u);
        let two = place(way, at, 1u);
        let second = two.much / max(one.much + two.much, 0.001);
        there = mix(five(one.way, a, b, 0u), five(two.way, a, b, 1u), second);
    } else {
        // All along the arc, a little to one side and the other. More than a fifth of a turn is too much for it.
        let looks = clamp(ceil(arc / 0.02), 5.0, 16.0);
        let step_ = over * min(1.0, 1.2 / arc) / looks;
        // With a fixed end: where a surface has no normal `looks` isn't a number, and it would go on for ever.
        for (var k = 0; k < 16; k++) {
            let i = f32(k);
            if (i >= looks) { break; }
            let side = select(-1.0, 1.0, fract(i * 0.5) > 0.25);
            there += look(normalize(in_cube(r + step_ * (i + 0.5 - looks * 0.5))), a * side);
        }
        there /= looks;
    }
    let shade = mix(1.0, 0.25, smoothstep(0.3, 0.9, -r.y));
    return vec4<f32>(there.rgb * shade, there.a);
}
