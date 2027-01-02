// What stands round your car, for what mirrors it: see surroundings.rs.
import long_detour::look::bent::bent;

@group(constants::MATERIAL_BIND_GROUP) @binding(101) var round_it: texture_cube<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var round_it_sampler: sampler;

/// Whether there's a picture of it: not in the low setting, nor in the first few frames.
fn is_seen() -> bool {
    return dot(bent.dirt.zw, bent.dirt.zw) > 0.5;
}

/// The road in one's own headlamps is so bright that it would run along every edge as a row of dots.
const LIT_ROAD: f32 = 0.25;

/// How far each picture reaches past its side, as in surroundings.rs.
const REACH: f32 = 1.25;
/// Metres from the car to what stands beside the road, and from its middle down to the road.
const BESIDE: f32 = 9.0;
const HIGH: f32 = 0.9;

/// Which side `way` is on, as WebGPU counts them. Never the one below, which isn't drawn.
fn side_of(way: vec3<f32>) -> u32 {
    let a = abs(way);
    if (way.y > max(a.x, a.z)) { return 2u; }
    if (a.x >= a.z) { return select(1u, 0u, way.x > 0.0); }
    return select(5u, 4u, way.z > 0.0);
}

/// `there`, metres from the car, as seen from where `side` was drawn.
fn from_there(there: vec3<f32>, side: u32) -> vec3<f32> {
    let was = bent.drawn[side];
    let off = vec2<f32>(there.x - was.x, there.z - was.y);
    return vec3<f32>(off.x * was.z + off.y * was.w, there.y, off.y * was.z - off.x * was.w);
}

/// How far what's in direction `way` is from the middle of `side`'s picture: 1 is its edge.
fn off_middle(way: vec3<f32>, side: u32) -> f32 {
    let a = abs(way);
    if (side == 2u) { return select(9.0, max(a.x, a.z) / max(way.y, 0.001), way.y > 0.0) / REACH; }
    if (side < 2u) { return select(9.0, max(a.y, a.z) / max(a.x, 0.001), (way.x > 0.0) == (side == 0u)) / REACH; }
    return select(9.0, max(a.x, a.y) / max(a.z, 0.001), (way.z > 0.0) == (side == 4u)) / REACH;
}

/// `way` as the picture of `side` has it, which reaches past its edges.
fn in_picture(way: vec3<f32>, side: u32) -> vec3<f32> {
    let a = abs(way);
    const EDGE: f32 = 0.985;
    if (side == 2u) { return vec3<f32>(clamp(way.xz / (max(a.y, 0.001) * REACH), vec2<f32>(-EDGE), vec2<f32>(EDGE)), 1.0).xzy; }
    if (side < 2u) { return vec3<f32>(select(-1.0, 1.0, side == 0u), clamp(way.yz / (max(a.x, 0.001) * REACH), vec2<f32>(-EDGE), vec2<f32>(EDGE))); }
    return vec3<f32>(clamp(way.xy / (max(a.z, 0.001) * REACH), vec2<f32>(-EDGE), vec2<f32>(EDGE)), select(-1.0, 1.0, side == 4u));
}

/// Where in the pictures to look for what's in direction `way` from the car. Each is as old as it is, and
/// was drawn from elsewhere: so this goes to where `way` meets the road or what stands along it, and
/// looks there from where the picture was drawn.
fn found(way: vec3<f32>) -> vec3<f32> {
    let far = min(BESIDE / max(length(way.xy), 0.001), HIGH / max(-way.y, 0.001));
    let there = way * min(far, 300.0 / max(length(way), 0.001));
    var side = side_of(way);
    var then = from_there(there, side);
    if (off_middle(then, side) > 1.0) {
        side = side_of(then);
        then = from_there(there, side);
    }
    return in_picture(then, side);
}

/// What the pictures have at `at`. `way` is where that is from the car.
fn look(at: vec3<f32>, way: vec3<f32>) -> vec4<f32> {
    let there = textureSampleLevel(round_it, round_it_sampler, at, 0.0);
    let most = max(there.r, max(there.g, there.b));
    let allowed = mix(LIT_ROAD, 1000.0, smoothstep(-0.12, 0.0, way.y / max(length(way), 0.001)));
    return vec4<f32>(there.rgb * min(1.0, allowed / max(most, 0.001)), there.a);
}

/// The direction to look in for `r`, from the car. Right below is the car's own shade, and there's no
/// picture of that.
fn from_car(r: vec3<f32>) -> vec3<f32> {
    let ahead = bent.dirt.zw;
    let flat_ = vec2<f32>(dot(r.xz, vec2<f32>(-ahead.y, ahead.x)), dot(r.xz, ahead));
    return vec3<f32>(flat_.x, max(r.y, -0.85 * max(abs(flat_.x), abs(flat_.y))), flat_.y);
}

/// What stands in direction `r`, lit, hazed and exposed, times how much of it there is; and that, 0
/// to 1. The rest is sky. `over`: how `r` turns from one pixel to the next, where it does so most.
/// Where metal curves a lot, all of that arc falls into one pixel, and a few looks would flicker.
fn seen(r: vec3<f32>, over: vec3<f32>) -> vec4<f32> {
    let way = from_car(r);
    let arc = length(over);
    let at = found(way);
    // Half a pixel of the cube to all sides, so that those don't show.
    let a = normalize(cross(at, select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(1.0, 0.0, 0.0), abs(at.y) > 0.9))) * 0.008;
    let b = cross(at, a);
    var there = vec4<f32>(0.0);
    if (arc < 0.03) {
        // Five evenly round a small circle of ways.
        there = 0.2 * (look(at + a, way) + look(at + a * 0.309 + b * 0.951, way) + look(at + a * 0.309 - b * 0.951, way)
            + look(at - a * 0.809 + b * 0.588, way) + look(at - a * 0.809 - b * 0.588, way));
    } else {
        // All along the arc, a little to one side and the other. More than a fifth of a turn is too much for it.
        let looks = clamp(ceil(arc / 0.02), 5.0, 16.0);
        let step_ = over * min(1.0, 1.2 / arc) / looks;
        // With a fixed end: where a surface has no normal `looks` isn't a number, and it would go on for ever.
        for (var k = 0; k < 16; k++) {
            let i = f32(k);
            if (i >= looks) { break; }
            let side = select(-1.0, 1.0, fract(i * 0.5) > 0.25);
            let one = from_car(r + step_ * (i + 0.5 - looks * 0.5));
            there += look(found(one) + a * side, one);
        }
        there /= looks;
    }
    let shade = mix(1.0, 0.25, smoothstep(0.3, 0.9, -r.y));
    return vec4<f32>(there.rgb * shade, there.a);
}
