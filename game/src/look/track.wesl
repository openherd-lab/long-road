// The race track: its asphalt, paint, kerbs and gravel. ground.wesl does the rest with them, the water above all.
// The widths and where bends have kerbs and gravel are those in crates/road/src/lap.rs, or cars would drive on
// something else than one sees.
import long_detour::look::skins::{WORN, Skin, skin, blend, noise};
import long_detour::look::light::{hash, horizon, wet};
import bevy_pbr::render::mesh_view_bindings::{light_probes, environment_map_sampler};
import long_detour::look::sums::{power, squared};
@if(ENVIRONMENT_MAP && MULTIPLE_LIGHT_PROBES_IN_ARRAY) import bevy_pbr::render::mesh_view_bindings::specular_environment_maps;
@if(ENVIRONMENT_MAP && !MULTIPLE_LIGHT_PROBES_IN_ARRAY) import bevy_pbr::render::mesh_view_bindings::specular_environment_map;

/// Its asphalt, among the pictures: the long road's place, or after the others where that one is there too.
@if(BESIDE) const PAVED: i32 = 6;
@if(!BESIDE) const PAVED: i32 = 0;

/// The clouds as a film of water so rough mirrors them in direction `d`, in the picture's units: the same
/// picture of them that the cars mirror.
@if(ENVIRONMENT_MAP)
fn clouds(d: vec3<f32>, rough: f32) -> vec3<f32> {
    let level = rough * f32(light_probes.smallest_specular_mip_level_for_view);
    let way = vec3<f32>(d.x, max(d.y, 0.02), -d.z);
    @if(MULTIPLE_LIGHT_PROBES_IN_ARRAY)
    let c = textureSampleLevel(specular_environment_maps[max(light_probes.view_cubemap_index, 0)], environment_map_sampler, way, level).rgb;
    @if(!MULTIPLE_LIGHT_PROBES_IN_ARRAY)
    let c = textureSampleLevel(specular_environment_map, environment_map_sampler, way, level).rgb;
    // As measured beside Project Endurance: greyer than the sky, and darker.
    let grey = vec3<f32>(1.16, 1.0, 0.80) * 0.65;
    // Looked down into, water shows more of the clouds' light and dark than there is: under an even sky a
    // ring has nothing to bend. Not seen flat, where it would only dazzle.
    let bright = clamp(dot(c, vec3<f32>(0.2126, 0.7152, 0.0722)) / 1.3, 0.45, 2.0);
    let more = power(bright, 2.7 * smoothstep(0.12, 0.45, d.y));
    return c * more * grey * light_probes.intensity_for_view / 800.0;
}
@if(!ENVIRONMENT_MAP)
fn clouds(d: vec3<f32>, rough: f32) -> vec3<f32> { return horizon(d); }

/// The start line's near edge, metres along.
const LINE: f32 = 0.0;
/// Where the metres along jump back by a whole lap (game/src/track/ground.rs): they end at the first
/// and go on from the second. The asphalt may have a joint there, a puddle mayn't be cut in two.
const JOINT: vec2<f32> = vec2<f32>(4642.15, -504.58);

/// What one still sees of the stones' own colours under a film of water: their mean.
const STONES: vec3<f32> = vec3<f32>(0.120, 0.113, 0.100);

/// 1 at the joint, 0 from 14 metres on.
fn jointed(s: f32) -> f32 { return smoothstep(14.0, 2.0, min(abs(s - JOINT.x), abs(s - JOINT.y))); }

/// Half the asphalt's width, how it bends there (1/m, to the right), and metres right of the middle.
struct Track { half: f32, bend: f32, lat: f32 }

/// How much of an edge the bend has here: first 1.3 m of kerb, then 3.5 m of lattice stones.
fn edged(t: Track) -> f32 { return smoothstep(0.0022, 0.0042, abs(t.bend)); }

/// Past the asphalt, metres.
fn past(t: Track) -> f32 { return abs(t.lat) - t.half; }

fn paved_to(t: Track, crumble: f32) -> f32 {
    return 1.0 - smoothstep(-0.03, 0.03, past(t) - 4.8 * edged(t) - crumble * 0.25);
}

fn gravel_bed(t: Track, small: f32, medium: f32) -> f32 {
    // The outside of a bend to the right is on the left.
    let much = smoothstep(0.0045, 0.0085, -t.bend * sign(t.lat));
    let ragged = (small - 0.5) * 0.7 + (medium - 0.5) * 0.8;
    let out = past(t) + ragged;
    return smoothstep(0.35, 0.65, much + (medium - 0.5) * 0.2) * smoothstep(5.8, 6.3, out) * (1.0 - smoothstep(23.5, 24.5, out));
}

/// Short, in soft patches from deep green to dry yellow a step or two wide, with the broad bands a mower
/// leaves. From afar paler. `c` and `high`: the photograph of grass, and how high it stands there. `wide`: metres of ground in a pixel, the way it has most of them. On a bank that
/// faces us that's little even far off, and one sees its tufts; flat land runs together.
fn mown(c: vec3<f32>, high: f32, p: vec2<f32>, medium: f32, dist: f32, wide: f32) -> vec3<f32> {
    let band = smoothstep(0.35, 0.65, noise(vec2<f32>(p.x * 0.33 + p.y * 0.05, p.y * 0.02) + 3.0));
    // Single bunches of blades, until they'd be finer than a pixel.
    let near = 1.0 - smoothstep(0.07, 0.20, wide);
    let bunch = noise(p * 4.1 + 29.0);
    // Their dark feet and bright tips, and finer ones between them. Blades near us have their own.
    let fine = 1.0 - smoothstep(0.15, 0.40, wide);
    let tufts = ((bunch - 0.5) * 0.8 * near + (noise(p * 2.1 + 3.0) - 0.5) * 0.7 * fine) * smoothstep(14.0, 28.0, dist);
    // The photograph's own blades: dark between them, pale where they stand up. 0.41 is its mean, so the turf is
    // as light as before. It's filtered as it's read: the blades fade by themselves as they get small.
    let blades = clamp((high - 0.41) * mix(4.0, 7.0, smoothstep(6.0, 20.0, dist)), -0.7, 0.9);
    let patchy = noise(p * 0.42 + 17.0) * 0.45 + noise(p * 1.15 + 5.0) * 0.27 + bunch * 0.16 * near + medium * 0.12 + 0.08 * (1.0 - near);
    // From afar the patches run together, or a bank looks like a cow's hide: what's left are broad, soft ones.
    let broad = 0.22 + 0.55 * (noise(p * 0.06 + 51.0) - 0.5);
    let dry = mix(smoothstep(0.46, 0.74, patchy), broad, 0.75 * smoothstep(20.0, 55.0, dist));
    let grass = mix(vec3<f32>(0.010, 0.040, 0.003), vec3<f32>(0.082, 0.084, 0.018), dry);
    // Seen flat, one looks at the blades' pale tips.
    return mix(c * 0.54, grass, 0.9) * (1.0 + tufts + blades) * mix(0.9, 1.1, band) * mix(1.0, 1.9, smoothstep(12.0, 80.0, dist));
}

/// How near the water is to standing on it, 0 to 1: flat hollows with ragged edges, drawn out along the track.
fn standing(t: Track, s: f32) -> f32 {
    let wide = noise(vec2<f32>(t.lat * 0.22 + 11.0, s * 0.018)) * 0.30 + noise(vec2<f32>(t.lat * 0.60, s * 0.15) + 40.0) * 0.44
        + noise(vec2<f32>(t.lat * 1.9, s * 0.8) + 20.0) * 0.26;
    // Most of it where the cars have pressed the road down.
    let worn = 0.07 * exp(-squared((t.lat - 1.2 + 3.0 * (noise(vec2<f32>(7.0, s * 0.02)) - 0.5)) / 1.6));
    // Apart from each other, with the road dark between them.
    return 0.5 + (wide - 0.5) * 1.5 + worn - 0.06 * smoothstep(0.0, 1.0, past(t) + 1.0) - jointed(s);
}

/// A band from -`half` to `half`, soft by a pixel.
fn line(off: f32, half: f32, soft: f32) -> f32 {
    return 1.0 - smoothstep(half - soft, half + soft, abs(off));
}

/// Stones with holes for the grass, behind the kerbs. Further off than one could count them: their mean.
fn lattice(a: Skin, t: Track, s: f32, fine: vec2<f32>) -> Skin {
    var k = a;
    let q = vec2<f32>(t.lat / 0.42, s / 0.30);
    let cell = fract(q + vec2<f32>(0.5 * floor(q.y), 0.0) * 1.0) - 0.5;
    let wide = abs(cell.x) + abs(cell.y) * 0.9;
    let blur = max(fine.x / 0.42, fine.y / 0.30);
    let hole = mix(1.0 - smoothstep(0.30 - blur, 0.34 + blur, wide), 0.25, smoothstep(0.4, 1.0, blur));
    let worn = noise(vec2<f32>(t.lat * 0.9, s * 0.6));
    k.c = mix(vec3<f32>(0.085, 0.086, 0.088) * (0.7 + 0.6 * worn), vec3<f32>(0.034, 0.042, 0.014), hole);
    k.r = mix(0.6, 0.95, hole);
    k.h = mix(0.75, 0.2, hole);
    return k;
}

/// The places of the cars at the start, one left, one right, eight metres apart.
fn starting_box(lat: f32, s: f32, across: f32, along: f32) -> f32 {
    let i = floor((s - LINE - 2.0) / 8.0);
    if (i < 0.0 || i > 15.0) { return 0.0; }
    let front = s - LINE - 2.0 - i * 8.0 - 6.0;
    let off = lat - select(-3.2, 3.2, fract(i * 0.5) > 0.25);
    let soft = along * 0.7 + 0.004;
    let bar = line(front, 0.06, soft) * line(off, 1.35, across);
    let legs = line(abs(off) - 1.29, 0.06, across) * line(front + 0.45, 0.45, soft);
    return max(bar, legs);
}

/// Black marks of tyres that locked or spun: pairs, tens of metres long, near where everybody drives.
fn skidded(lat: f32, s: f32, ideal: f32, soft: f32) -> f32 {
    var sum = 0.0;
    for (var k = 0; k < 3; k++) {
        let along = s / 83.0 + f32(k) * 0.37;
        let one = vec2<f32>(floor(along), f32(k) * 7.0);
        if (hash(one) < 0.35) { continue; }
        let t = fract(along);
        let ends = smoothstep(0.02, 0.10, t) * smoothstep(0.35 + 0.6 * hash(one + 3.0), 0.25, t * 0.9);
        let middle = ideal * 0.8 + (hash(one + 5.0) - 0.5) * 5.0 + (hash(one + 9.0) - 0.5) * 5.0 * t * t;
        sum += line(abs(lat - middle) - 0.80, 0.13, soft + 0.03) * ends * (0.55 + 0.45 * hash(one + 11.0));
    }
    return min(sum, 1.0) * (1.0 - jointed(s)) * clamp(0.5 / max(soft, 0.1), 0.0, 1.0);
}

fn race_track(t: Track, uv: vec2<f32>, rx: vec2<f32>, ry: vec2<f32>, fine: vec2<f32>) -> Skin {
    let s = uv.y;
    var a = skin(PAVED, uv, rx, ry, 0.50);
    // Laid in one piece, without joints: older and newer patches run into each other.
    let age = noise(vec2<f32>(t.lat * 0.16 + 5.0, s * 0.03)) * 0.55 + noise(vec2<f32>(t.lat * 0.5, s * 0.11)) * 0.45;
    // Soaked, a fiftieth of it would be seen: too little for reading another photograph.
    let soaked = smoothstep(0.55, 1.0, wet());
    if (soaked < 0.95) { a = blend(a, skin(WORN, uv + vec2<f32>(0.4, 0.0), rx, ry, 0.55), smoothstep(0.45, 0.7, age) * 0.18); }
    a.c *= mix(0.95, 1.35, age);
    a.c = mix(a.c, STONES * mix(0.90, 1.20, age), 0.9 * soaked);
    // What one still sees of it from twenty metres on: stones in clumps, and dirt.
    let clumps = skin(PAVED, uv.yx, rx.yx, ry.yx, 0.07);
    let dirt = noise(vec2<f32>(t.lat * 2.3, s * 0.9) + 50.0) * 0.6 + noise(vec2<f32>(t.lat * 7.0, s * 3.1)) * 0.4;
    a.c *= mix(0.92, 1.08, clumps.h) * mix(0.93, 1.07, dirt);
    a.r += (clumps.h - 0.5) * 0.05;
    let soft = fine.x * 0.7 + 0.004;
    // Rubber where everybody drives: across to the inside of each bend.
    let ideal = clamp(t.bend * 90.0, -1.0, 1.0) * (t.half - 2.2);
    a.c *= 1.0 - 0.22 * exp(-squared((t.lat - ideal) / 2.0));
    let rubber = skidded(t.lat, s, ideal, soft);
    a.c *= 1.0 - 0.8 * rubber;
    a.n *= 1.0 - 0.6 * rubber;

    // White edges, worn where the stones stand up.
    let worn = smoothstep(0.25, 0.60, noise(vec2<f32>(t.lat * 9.0, s * 2.3)) * 0.5 + noise(vec2<f32>(t.lat * 31.0, s * 27.0)) * 0.3 + a.h * 0.3);
    var paint = line(past(t) + 0.14, 0.065, soft) * mix(0.75, worn, 0.7);
    var colour = vec3<f32>(1.15, 1.13, 1.08);
    paint = max(paint, starting_box(t.lat, s, soft, fine.y) * mix(0.9, worn, 0.6));
    // The start line: two rows of squares.
    if (s > LINE && s < LINE + 1.8) {
        let square = floor(vec2<f32>(t.lat, s - LINE) / 0.9);
        let white = abs(fract((square.x + square.y) * 0.5) * 2.0);
        // Every car crosses it: blotches of dirt, and a little soot drawn out along the way where they drive.
        let blotch = noise(vec2<f32>(t.lat, s) * 7.0 + 70.0) * 0.6 + noise(vec2<f32>(t.lat * 23.0, s * 9.0)) * 0.4;
        let driven = exp(-squared((abs(t.lat - ideal) - 0.8) / 0.5)) * noise(vec2<f32>(t.lat * 11.0, s * 0.7));
        let soot = smoothstep(0.45, 0.75, blotch) * 0.6 + driven * 0.7;
        paint = mix(0.95, worn, 0.35) * (1.0 - 0.35 * rubber);
        colour = mix(vec3<f32>(0.015), vec3<f32>(1.15, 1.12, 1.05) * mix(1.0, 0.45, min(soot, 1.0)), step(0.5, white));
    }
    a.c = mix(a.c, colour, paint);
    a.r = mix(min(a.r, 1.0) + rubber, 0.5, paint); // Over 1 is rubber: see ground.wesl.

    // Kerbs: red and white by turns, three slabs each, sooty from tyres.
    let on = smoothstep(-soft, soft, past(t));
    if (on > 0.0) {
        let red = smoothstep(-fine.y, fine.y, abs(fract(s / 6.0) - 0.5) * 6.0 - 1.5);
        let gap = line(abs(fract(s) - 0.5) - 0.5, 0.012, fine.y * 0.7 + 0.004) * clamp(0.03 / max(fine.y, 0.01), 0.0, 1.0);
        let soot = noise(vec2<f32>(t.lat * 1.3, s * 0.22)) * 0.6 + noise(vec2<f32>(t.lat * 6.0, s * 1.7)) * 0.4;
        var k = a;
        k.c = mix(vec3<f32>(0.50, 0.49, 0.47), vec3<f32>(0.33, 0.022, 0.020), red) * mix(0.45, 1.05, smoothstep(0.2, 0.7, soot));
        k.c *= 1.0 - 0.7 * gap;
        k.r = 0.55;
        k.h = 0.8;
        k.n *= 0.5;
        k = blend(k, lattice(a, t, s, fine), smoothstep(-soft, soft, past(t) - 1.3 * edged(t)));
        a = blend(a, k, on);
    }
    return a;
}
