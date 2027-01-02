// What's round a car, for what mirrors it: paint, chrome and glass.

import long_detour::look::sums::power;

/// 0 to 1, by chance.
fn dice(p: vec3<f32>) -> f32 {
    var q = fract(p * 0.1031);
    q += dot(q, q.zyx + 31.32);
    return fract((q.x + q.y) * q.z);
}

fn blots(p: vec3<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let e = vec2<f32>(0.0, 1.0);
    let low = mix(mix(dice(i), dice(i + e.yxx), u.x), mix(dice(i + e.xyx), dice(i + e.yyx), u.x), u.y);
    let high = mix(mix(dice(i + e.xxy), dice(i + e.yxy), u.x), mix(dice(i + e.xyy), dice(i + e.yyy), u.x), u.y);
    return mix(low, high, u.z);
}

/// How much of the sky's light comes back from direction `r`, 0 to 1. Only the sky is in the picture
/// that paint mirrors, so the road, the verge and the trees beside it have to be taken out of it.
/// `sharp` is 0 in paint, whose flakes blur them, and 1 in chrome.
fn skyline(at: vec3<f32>, r: vec3<f32>, sharp: f32) -> f32 {
    // Where the line of sight meets the trees, some metres off: they slide along the car as it drives.
    let away = at.xz + r.xz * (11.0 / max(length(r.xz), 0.25));
    let trees = mix(0.45, blots(vec3<f32>(away * 0.16, 3.0)), 0.5 + 0.4 * sharp)
        + (blots(vec3<f32>(away * 0.7, 8.0)) - 0.5) * 0.3 * sharp;
    let top = 0.02 + 0.50 * trees * trees;
    let edge = mix(0.20, 0.05, sharp);
    // The road is darkest right below, and mirrors the sky itself the flatter one looks at it.
    let road = mix(0.55, 0.22, clamp(-r.y * 1.6, 0.0, 1.0)) * mix(1.0, 0.45, sharp);
    return mix(road, 1.0, smoothstep(top - edge, top + edge, r.y));
}

/// How rough a surface looks in a pixel in which it turns by so much, across and down. Without this
/// the gloss of a sharp edge is brighter than any smoothing can take, and breaks into dots.
/// `most` is how much of it counts at most.
fn smoother(rough: f32, turns: vec2<f32>, most: f32) -> f32 {
    let spread = min(0.5 * dot(turns, turns), most);
    return power(rough * rough * rough * rough + spread, 0.25);
}
