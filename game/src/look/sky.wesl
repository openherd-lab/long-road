import bevy_pbr::render::{forward_io::VertexOutput, mesh_view_bindings::{view, globals}};
import long_detour::look::light::{dull, dull_turned, through, SUN, exposed, horizon, noise, hash, night, cloud, left, lightning, windows};
import long_detour::look::sums::{power, power3};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var photo: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var photo_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var dull_photo: texture_2d<f32>;

const TURN: f32 = 6.2831853;

/// Straight behind, one full turn meets the next: how much of the other one to mix in, up to half,
/// so that there's no edge. Ahead it's 0.
fn meets(az: f32) -> f32 {
    return 0.5 * smoothstep(2.5, 0.5 * TURN, abs(az));
}

/// Mountains on the horizon, as heights in radians by direction.
fn ridge(az: f32, wide: f32, seed: f32) -> f32 {
    let other = meets(az);
    var high = one_ridge(az, wide, seed);
    if (other > 0.0) { high = mix(high, one_ridge(az - sign(az) * TURN, wide, seed), other); }
    return high;
}

fn one_ridge(az: f32, wide: f32, seed: f32) -> f32 {
    let x = az * wide;
    return noise(vec2<f32>(x, seed)) * 0.55 + noise(vec2<f32>(x * 2.3, seed + 7.0)) * 0.27
        + noise(vec2<f32>(x * 5.1, seed + 13.0)) * 0.12 + noise(vec2<f32>(x * 13.0, seed + 19.0)) * 0.05;
}

/// Curtains of light, high up: green at the hem, violet above. They come and go within minutes.
fn northern_lights(elev: f32, az: f32) -> vec3<f32> {
    if (elev < 0.02) { return vec3<f32>(0.0); }
    let t = globals.time;
    var sum = vec3<f32>(0.0);
    for (var i = 0; i < 3; i++) {
        let f = f32(i);
        // Each hangs from a line that winds across the sky.
        let wind = noise(vec2<f32>(az * 2.3 + f * 17.0, t * 0.021 + f * 5.0)) * 0.26 + noise(vec2<f32>(az * 7.0 - t * 0.03, f * 9.0)) * 0.05;
        let hem = 0.045 + f * 0.085 + wind;
        let above = elev - hem;
        let folds = 0.35 + 0.65 * noise(vec2<f32>(az * 46.0 + wind * 60.0 + t * 0.11, f * 3.0));
        let there = smoothstep(0.40, 0.75, noise(vec2<f32>(az * 1.4 + f * 7.0 - t * 0.013, 40.0 + t * 0.017)));
        let light = smoothstep(-0.012, 0.012, above) * exp(-max(above, 0.0) * 9.0) * folds * there;
        sum += mix(vec3<f32>(0.10, 0.95, 0.42), vec3<f32>(0.52, 0.16, 0.85), smoothstep(0.02, 0.24, above)) * light;
    }
    return sum * 0.30;
}

/// A shooting star now and then.
fn falling(d: vec3<f32>) -> vec3<f32> {
    let turn = globals.time / 7.0;
    let which = floor(turn);
    let t = fract(turn) * 7.0 / 0.7;
    if (t > 1.0 || hash(vec2<f32>(which, 3.0)) < 0.45) { return vec3<f32>(0.0); }
    let az = (hash(vec2<f32>(which, 7.0)) - 0.62) * 1.5;
    let from_ = vec2<f32>(az, 0.18 + 0.25 * hash(vec2<f32>(which, 11.0)));
    let way = normalize(vec2<f32>(hash(vec2<f32>(which, 13.0)) - 0.5, -0.45));
    let here = vec2<f32>(atan2(d.x, -d.z), asin(clamp(d.y, -1.0, 1.0))) - from_;
    let along = dot(here, way);
    let across = abs(dot(here, vec2<f32>(-way.y, way.x)));
    let head = t * 0.22;
    let tail = smoothstep(head - 0.09, head, along) * step(along, head);
    return vec3<f32>(0.9, 0.95, 1.0) * tail * smoothstep(0.0016, 0.0004, across) * sin(t * 3.14159) * 1.6;
}

/// The sky without a storm: the photograph's evening, then stars, moon and northern lights.
fn fair_sky(d: vec3<f32>, elev: f32, az: f32) -> vec3<f32> {
    let t = 1.0 - power(max(elev, 0.0) / 1.5707963, 1.0 / 1.4);
    let v = textureSampleLevel(photo, photo_sampler, vec2<f32>(az / 6.2831853 + 0.5, clamp(t, 0.001, 0.999)), 0.0).rgb;
    let u = min(v, vec3<f32>(0.985));
    var c = u / (1.0 - u);
    let away = acos(clamp(dot(d, SUN), -1.0, 1.0));
    // The photograph is balanced cool; an evening is warmer near the sun.
    c *= mix(vec3<f32>(0.96, 0.97, 1.02), vec3<f32>(1.25, 0.96, 0.66), exp(-away * 1.5));
    let n = night();
    // The photograph has the sun in it: it has to go when the sun does.
    let gone = smoothstep(0.0, 0.14, n);
    let shape = c / (1.0 + c * 1.1);
    // What's left is its clouds, lit from below the horizon: fire low down, blue above.
    let fire = exp(-max(elev, 0.0) * 5.0) * exp(-away * 0.9) * (1.0 - smoothstep(0.35, 0.8, n));
    let dusk = mix(vec3<f32>(0.62, 0.86, 1.30), vec3<f32>(3.4, 1.25, 0.50), clamp(fire * 1.5, 0.0, 1.0));
    c = mix(c, shape * shape * (1.0 - 0.45 * exp(-away * 11.0)) * 1.9 * dusk, gone) * left();
    if (n > 0.45) {
        // Stars, one in some of the squares of a net over the sky; and the moon, above where the sun went.
        let up = max(elev, 0.0);
        let net = vec2<f32>(az * max(cos(elev), 0.05), elev) * 95.0;
        let square = floor(net);
        let spot = vec2<f32>(hash(square), hash(square + 31.0)) * 0.7 + 0.15;
        let size = hash(square + 57.0);
        let wide = max(fwidth(elev) * 95.0, 0.03);
        let star = smoothstep(wide * 1.1, 0.0, length(fract(net) - spot)) * smoothstep(0.84, 1.0, size) * size;
        c += vec3<f32>(0.85, 0.92, 1.0) * star * 0.75 * smoothstep(0.5, 0.95, n) * smoothstep(0.03, 0.30, up);
        let high = normalize(vec3<f32>(SUN.x, 0.205, SUN.z));
        let off = acos(clamp(dot(d, high), -1.0, 1.0));
        let rise = smoothstep(0.6, 0.9, n);
        c += (vec3<f32>(2.6, 2.7, 2.6) * smoothstep(0.0135, 0.0115, off) * (0.72 + 0.28 * noise(d.xy * 210.0))
            + vec3<f32>(0.10, 0.14, 0.22) * exp(-off * 9.0)) * rise;
    }
    if (n > 0.8) {
        var lights = northern_lights(elev, az);
        let other = meets(az);
        if (other > 0.0) { lights = mix(lights, northern_lights(elev, az - sign(az) * TURN), other); }
        c += lights * smoothstep(0.85, 1.0, n) * (1.0 - cloud()) + falling(d);
    }
    c = mix(c, horizon(d), exp(-max(elev, 0.0) * 17.0) * 0.75);
    // The sun goes down behind the hills.
    let sunk = acos(clamp(dot(d, normalize(vec3<f32>(SUN.x, SUN.y - n * 0.42, SUN.z))), -1.0, 1.0));
    c += (vec3<f32>(60.0, 34.0, 13.0) * mix(vec3<f32>(1.0), vec3<f32>(0.5, 0.2, 0.07), smoothstep(0.0, 0.35, n)) * smoothstep(0.0105, 0.0085, sunk)
        + vec3<f32>(3.2, 1.7, 0.6) * exp(-sunk * 24.0) * (1.0 - smoothstep(0.15, 0.45, n)));
    return c;
}

/// The darkest and the brightest in an overcast day's photograph: HELD in tools/grey_sky.py. Between them it has
/// even steps of the light's logarithm.
const HELD: vec2<f32> = vec2<f32>(0.42, 3.2);

/// An overcast day from its photograph, which tools/grey_sky.py made as bright as it's to be. Low down
/// it's lost in the rain.
fn overcast(d: vec3<f32>) -> vec3<f32> {
    let elev = asin(clamp(d.y, -1.0, 1.0));
    let t = 1.0 - power(max(elev, 0.0) / 1.5707963, 1.0 / 1.4);
    let across = fract((atan2(d.x, -d.z) + dull_turned()) / TURN + 0.5);
    let v = textureSampleLevel(dull_photo, photo_sampler, vec2<f32>(across, clamp(t, 0.001, 0.999)), 0.0).rgb;
    return mix(HELD.x * power3(vec3<f32>(HELD.y / HELD.x), v), horizon(d), exp(-max(elev, 0.0) * 16.0) * 0.9) + lightning() * 0.6;
}

/// Clouds as they're seen, measured in seven views beside Project Endurance: darker ones, and brighter gaps
/// between them. High up it takes light away, lower down it gives some. What they light stays as it was.
fn parted(c: vec3<f32>, up: f32) -> vec3<f32> {
    let middle = mix(0.42, 1.21, smoothstep(0.25, 0.70, up));
    let bright = clamp(dot(c, vec3<f32>(0.2126, 0.7152, 0.0722)) / middle, 0.4, 3.0);
    return c * power(bright, 0.58 * smoothstep(0.0, 0.10, up));
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let d = normalize(in.world_position.xyz - view.world_position);
    // Where only one of them is seen, only that one is worked out.
    let grey = dull();
    var c = vec3<f32>(0.0);
    if (grey < 1.0) { c = exposed(evening(d)); }
    if (grey > 0.0) { c = mix(c, parted(exposed(overcast(d)), d.y), smoothstep(0.0, 1.0, grey)); }
    return vec4<f32>(c, 1.0);
}

/// The long road's sky in direction `d`: a fair evening, a storm, or something between them.
fn evening(d: vec3<f32>) -> vec3<f32> {
    let elev = asin(clamp(d.y, -1.0, 1.0));
    let az = atan2(d.x, -d.z);
    let n = night();
    let storm = cloud();
    var c = vec3<f32>(0.0);
    // Closed clouds hide all of it.
    if (storm < 0.999) { c = fair_sky(d, elev, az); }
    if (storm > 0.0) {
        // Clouds on a ceiling, seen from below: they crowd together towards the horizon.
        let at = d.xz / (max(d.y, 0.0) + 0.16);
        let drift = vec2<f32>(globals.time * 0.012, globals.time * 0.02);
        let lumps = noise(at * 1.1 + drift) * 0.5 + noise(at * 2.7 + drift * 1.7 + 5.0) * 0.28 + noise(at * 6.3 + drift * 2.3 + 9.0) * 0.15 + noise(at * 14.0 + 3.0) * 0.07;
        let lit = max(smoothstep(0.38, 0.70, lumps), dull() * mix(0.62, 1.10, smoothstep(0.34, 0.68, lumps)));
        let grey = mix(vec3<f32>(0.030, 0.036, 0.048), vec3<f32>(0.175, 0.190, 0.215), lit) * through() * left() + lightning() * (0.25 + lumps);
        // It thickens in patches, and lets the last light through at the edge.
        let shut = smoothstep(0.0, 1.0, clamp(storm * 1.9 - 0.9 * lumps, 0.0, 1.0));
        c = mix(c, mix(horizon(d), grey, smoothstep(-0.01, 0.09, elev)), shut);
    }

    let far = horizon(vec3<f32>(d.x, 0.02, d.z));
    let edge = 0.0012;
    let a = 0.012 + 0.085 * ridge(az, 3.1, 3.0);
    c = mix(c, far * 0.80 + vec3<f32>(0.00, 0.005, 0.02), smoothstep(edge, -edge, elev - a));
    let b = 0.004 + 0.062 * ridge(az, 4.7, 31.0);
    c = mix(c, far * 0.64 + vec3<f32>(0.0, 0.006, 0.016), smoothstep(edge, -edge, elev - b));
    c = mix(c, far * 0.9, smoothstep(0.022, -0.012, elev) * 0.75);
    if (n > 0.35 && elev > -0.01 && elev < 0.03) {
        let window = windows(az);
        c += mix(vec3<f32>(1.5, 0.72, 0.22), vec3<f32>(1.3, 1.0, 0.62), window.z) * window.x * smoothstep(0.0013, 0.0006, abs(elev - window.y));
    }
    return c;
}
