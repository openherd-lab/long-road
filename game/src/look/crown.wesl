// What a plant's model (plants.wesl) and its far picture (far.wesl) share, so that nobody sees one
// become the other: how it's lit and shaded, how it sways, and where one takes over.
import bevy_pbr::render::mesh_view_bindings::{view, globals};
import long_detour::look::light::{dull, SUN, sun_light, PI, sky_light, lamps, weather};
import long_detour::look::sums::power;

/// `leaf`: how much light comes through one; the photograph's size in pixels; 1 for grass, 0.25 for
/// bushes. `crown`: the middle's height, half its width and half its height, and the plant's height.
/// `far`: half the far picture's width; how far off it takes over; its size in pixels.
struct Form { leaf: vec4<f32>, crown: vec4<f32>, far: vec4<f32> }

/// How far a plant `away` metres off has gone from model to far picture, 0 to 1. In the first half the
/// picture comes, in the second the model goes: both by halves at once would let the sky through.
/// It takes half a second at our pace (plants/pace.rs), so nobody who stands still sees a tree twice.
fn faraway(away: f32, reach: f32) -> f32 {
    let full = reach * weather.eye.w;
    let over = clamp(weather.day.z / full, 0.002, 0.22);
    return clamp((away / full - 0.87) / over + 0.5, 0.0, 1.0);
}
fn picture_there(gone: f32) -> f32 { return min(gone * 2.0, 1.0); }
fn model_gone(gone: f32) -> f32 { return max(gone * 2.0 - 1.0, 0.0); }

/// Between 0 and 1, another for each pixel, evenly spread among neighbours (Jimenez's interleaved
/// gradient noise).
fn sieve(at: vec2<f32>) -> f32 {
    return fract(52.9829189 * fract(dot(floor(at), vec2<f32>(0.06711056, 0.00583715))));
}

/// `alpha` of something of which only `there` is left, 0 to 1. A pixel has four samples and so four
/// steps; the noise hides them. Whole pixels at once would be seen as dots against the sky.
fn partly(alpha: f32, there: f32, at: vec2<f32>) -> f32 {
    if (there >= 1.0) { return alpha; }
    return clamp(alpha * there + (sieve(at) - 0.5) * 0.25 * min(alpha, 1.0), 0.0, 1.0);
}

/// Of a pixel's four samples those that something covers of which `alpha` is there. Where leaves are
/// smaller than pixels they're there in part, and that part has to be seen: cut at a half, a crown becomes
/// a lump with a hard edge. `own`, 0 to 1: another for each plant or spray, so that the one behind doesn't
/// hide in the very samples of the one before it, and the sky come through both.
fn samples(alpha: f32, at: vec2<f32>, own: f32) -> u32 {
    let noise = sieve(at + floor(own * 7.0) * vec2<f32>(5.0, 3.0));
    // To the nearest quarter, give or take a little: with more noise it's seen as dots.
    let many = u32(clamp(alpha * 4.0 + 0.5 + (noise - 0.5) * 0.3, 0.0, 4.0));
    let first = u32(fract(own + sieve(at.yx)) * 3.999);
    let some = (1u << many) - 1u;
    return ((some << first) | (some >> (4u - first))) & 15u;
}

/// `alpha` with a hard edge at `cut` where the picture is as large as it's drawn or larger, and nearly
/// as it is where it's smaller by `lod` halvings: `soft` times as steep. Where many sprays cover each
/// other that's more, or each of them has a veil around it. With one sample a pixel there are no parts: then it's cut
/// wherever, and lower, or what's thin would be gone.
fn leafy(alpha: f32, cut: f32, sharp: f32, lod: f32, soft: f32) -> f32 {
    let small = smoothstep(0.0, 1.2, lod);
    var hard = cut;
    @if(!FOUR_SAMPLES) { hard = cut * (1.0 - 0.25 * small); }
    let edge = clamp((alpha - hard) * sharp + 0.5, 0.0, 1.0);
    @if(FOUR_SAMPLES) { return mix(edge, clamp((alpha - cut) * soft + 0.5, 0.0, 1.0), small); }
    @else { return edge; }
}

struct Leaf { @location(0) colour: vec4<f32>, @builtin(sample_mask) samples: u32 }

/// How far the wind moves what sways fully, at `p`.
fn wind(p: vec3<f32>) -> f32 {
    let t = globals.time;
    let gust = 0.4 + 0.6 * sin(dot(p.xz, vec2<f32>(0.05, 0.03)) - t * 0.8);
    // A storm bends everything over and shakes it.
    let storm = weather.cloud;
    return (0.16 + 0.34 * storm) * gust + (0.07 + 0.08 * storm) * sin(t * 2.3 + p.x * 0.7 + p.z * 0.9)
        + 0.10 * storm * sin(t * 6.1 + p.x * 1.3 - p.z * 0.8);
}

/// What a branch does by itself: it nods, each in its own time, and its leaves tremble, the more the
/// more light comes `through` them. `arm` is where on the plant it is, `full` how much it sways.
fn rustle(p: vec3<f32>, arm: vec3<f32>, full: f32, through: f32) -> vec3<f32> {
    let t = globals.time;
    let storm = weather.cloud;
    let gust = 0.55 + 0.45 * sin(dot(p.xz, vec2<f32>(0.05, 0.03)) - t * 0.8);
    let nod = full * gust * (0.05 + 0.09 * storm) * (sin(t * 1.7 + dot(arm, vec3<f32>(0.9, 1.3, 1.1))) + 0.5 * sin(t * 2.9 - dot(arm, vec3<f32>(1.7, 0.6, 1.4))));
    let tremble = gust * (0.008 + 0.012 * storm) * smoothstep(0.25, 0.45, through);
    let quick = sin(vec3<f32>(7.3, 8.9, 6.7) * t + arm.yzx * vec3<f32>(11.0, 9.0, 13.0));
    return vec3<f32>(0.3 * nod, nod, -0.2 * nod) + tremble * quick;
}

/// Where the tree that somebody ran into has gone, `high` metres up: see shaken.rs.
fn leant(root: vec3<f32>, high: f32) -> vec2<f32> {
    let h = clamp(high / 6.0, 0.0, 1.6);
    return weather.struck.zw * (h * h * step(distance(root.xz, weather.struck.xy), 0.3));
}

/// Some are a little yellower than others.
fn tinted(tint: f32) -> vec3<f32> {
    let warm = 0.94 + 0.12 * fract(tint * 37.0);
    return vec3<f32>(tint * warm, tint, tint / warm);
}

/// Wet trees are dark against a dull day's bright sky.
fn soaked() -> f32 { return mix(1.0, 0.42, dull()); }

/// How much sun comes through the crown itself to `q`, from its middle in half widths and heights.
/// `metres`: the crown's half width and half height.
fn through_crown(q: vec3<f32>, metres: vec2<f32>) -> f32 {
    let s = SUN / metres.xyx;
    let a = dot(s, s);
    let b = dot(q, s);
    let square = b * b - a * (dot(q, q) - 1.2);
    if (square <= 0.0) { return 1.0; }
    let root = sqrt(square);
    let inside = max(root - b, 0.0) / a - max(-root - b, 0.0) / a;
    return exp(-0.30 * inside);
}

struct Lights { sun: vec3<f32>, sky: vec3<f32> }

/// How much of the sun a leaf that looks along `n` gives back to us, by colour: what falls on it, and
/// what comes through it. A crown lets light round and through, so what falls on it is wrapped.
fn facing(n: vec3<f32>, V: vec3<f32>, passes: f32, wood: f32) -> vec3<f32> {
    let nl = dot(n, SUN);
    let front = mix(max(nl * 0.7 + 0.3, 0.0), max(nl, 0.0), wood);
    let into = max(dot(-V, SUN), 0.0);
    let through = passes * (0.45 + 3.4 * power(into, 3.0)) * (1.0 - wood);
    return front + through * vec3<f32>(1.12, 1.05, 0.62);
}

/// The light on a leaf, or on `wood`, before any shade. `V`: to the eye. `open`: to the sky.
fn lit(p: vec3<f32>, n: vec3<f32>, V: vec3<f32>, open: f32, passes: f32, wood: f32) -> Lights {
    var out: Lights;
    out.sun = sun_light() / PI * facing(n, V, passes, wood) * (0.35 + 0.65 * open);
    // Leaves catch a lamp whichever way they hang.
    out.sky = sky_light(n) * open + lamps(p, V) * 0.75;
    // The sky shines through leaves as the sun does, and deep in a crown they light each other: without
    // it a tree with the sun behind us is a black hole.
    // Under even clouds all light comes from above, and there is less of that.
    let round = (1.0 - 0.65 * dull()) * (sky_light(-n) * (0.5 * open) + sky_light(vec3<f32>(0.0, 1.0, 0.0)) * (1.0 - open));
    out.sky += round * vec3<f32>(1.0, 1.08, 0.66) * (1.0 - wood);
    return out;
}

/// Whether the car is over a place that is `along` it from its middle and `aside`, 0 to 1.
fn beneath(along: f32, aside: f32) -> f32 {
    return (1.0 - smoothstep(2.15, 2.6, along)) * smoothstep(-2.3 - weather.car.w, -2.1, along) * (1.0 - smoothstep(0.85, 1.1, abs(aside)));
}

/// How far down a corner of a tuft goes when the car is over any part of it. It stands at `foot`, and reaches
/// `wide` to both sides.
fn pressed(p: vec3<f32>, foot: vec3<f32>, wide: vec3<f32>) -> f32 {
    let arm = foot - weather.car.xyz;
    if (dot(arm, arm) > 100.0) { return 0.0; }
    let ahead = weather.ahead.xyz;
    let right = normalize(vec3<f32>(-ahead.z, 0.0, ahead.x));
    let at = vec2<f32>(dot(arm, ahead), dot(arm, right));
    let reach = vec2<f32>(dot(wide, ahead), dot(wide, right));
    var under = 0.0;
    for (var i = -2.0; i <= 2.0; i += 1.0) {
        let q = at + reach * i * 0.5;
        under = max(under, beneath(q.x, q.y));
    }
    let own = p - weather.car.xyz;
    // Just below the ground: lying on it, the blades' wide pictures would show.
    return max(own.y - ahead.y * dot(own, ahead) + 0.12, 0.0) * under;
}

/// Where a corner of a bush goes when the car is there: under it, or beside its doors.
fn gives_way(p: vec3<f32>, root: vec3<f32>) -> vec3<f32> {
    let arm = p - weather.car.xyz;
    if (dot(arm, arm) > 80.0) { return p; }
    let ahead = weather.ahead.xyz;
    let right = normalize(vec3<f32>(-ahead.z, 0.0, ahead.x));
    let along = dot(arm, ahead);
    let aside = dot(arm, right);
    let there = (1.0 - smoothstep(2.15, 2.6, along)) * smoothstep(-2.3 - weather.car.w, -2.1, along);
    let high = arm.y - ahead.y * along;
    // One that stands in the car's way goes under it, one beside that leans out.
    let stands = dot(root - weather.car.xyz, right);
    let under = 1.0 - smoothstep(0.65, 0.95, abs(stands));
    let side = sign(stands);
    let out = max(1.0 + 0.12 * high - aside * side, 0.0) * (1.0 - smoothstep(1.5, 2.3, high));
    return p + there * mix(right * side * out, vec3<f32>(0.0, -0.9 * max(high - 0.08, 0.0), 0.0), under);
}
