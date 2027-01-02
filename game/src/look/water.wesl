import bevy_pbr::render::{forward_io::VertexOutput, mesh_view_bindings::{view, globals}};
import long_detour::look::light::{SUN, PI, left, cloud, lightning, windows, night, sun_light, exposed, horizon, haze, hash, noise, sky_light, weather};
import long_detour::look::sums::{halfway, power};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var photo: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var photo_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var mirror: texture_2d<f32>;

fn slope(p: vec2<f32>) -> vec2<f32> {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let du = 6.0 * f * (1.0 - f);
    let a = hash(i);
    let b = hash(i + vec2<f32>(1.0, 0.0));
    let c = hash(i + vec2<f32>(0.0, 1.0));
    let d = hash(i + vec2<f32>(1.0, 1.0));
    return du * (vec2<f32>(b - a, c - a) + (a - b - c + d) * u.yx);
}

fn sky(d: vec3<f32>) -> vec3<f32> {
    let t = 1.0 - power(asin(clamp(d.y, 0.0, 1.0)) / 1.5707963, 1.0 / 1.4);
    let v = min(textureSampleLevel(photo, photo_sampler, vec2<f32>(atan2(d.x, -d.z) / 6.2831853 + 0.5, clamp(t, 0.001, 0.999)), 0.0).rgb, vec3<f32>(0.93));
    let fair = v / (1.0 - v) * left() * (1.0 - cloud()) + horizon(vec3<f32>(-d.x, d.y, -d.z)) * cloud();
    return mix(fair, horizon(d), exp(-d.y * 9.0) * 0.6);
}

/// How the waves that run out from a splash slope here, the same as in lake/waves.rs.
fn ring(p: vec2<f32>) -> vec2<f32> {
    let away = p - weather.ring.xy;
    let far = length(away);
    let behind = far - weather.ring.z;
    let within = (behind + 3.0) / 3.0;
    let group = exp(-within * within) * weather.ring.w / sqrt(1.0 + far * 0.2);
    return away / max(far, 0.01) * group * 1.96 * cos(behind * 1.96);
}

/// How white the lake is here: round a car that's in it, and a little behind.
fn foam(p: vec2<f32>, t: f32) -> f32 {
    let ahead = normalize(weather.ahead.xz + vec2<f32>(0.0, 0.0001));
    let away = p - weather.car.xz;
    let long = dot(away, ahead);
    let off = vec2<f32>(max(abs(long + 0.5) - 2.2, 0.0), max(abs(dot(away, vec2<f32>(-ahead.y, ahead.x))) - 0.7, 0.0));
    let near = 1.0 - length(off) / (0.8 + 2.4 * weather.ahead.w);
    if (near <= 0.0) { return 0.0; }
    // Lace: thin white threads round dark holes, that close up beside the car.
    let drift = p + vec2<f32>(sin(p.y * 1.3 + t * 0.8), sin(p.x * 1.1 - t * 0.7)) * 0.12;
    let thread = min(abs(noise(drift * 3.1) - 0.5), abs(noise(drift * 6.7 + 9.0) - 0.5) + 0.05);
    let fine = 0.55 + 0.45 * noise(p * 23.0 + t);
    let wide = 0.24 * near * near;
    return smoothstep(wide, wide * 0.35, thread) * fine * min(weather.ahead.w * 1.6, 1.0) * smoothstep(0.0, 0.75, near) * 0.85;
}

/// What the water at `p` mirrors, already lit, hazed and exposed, and 1 if there's an image of it at all:
/// else it mirrors the sky's photograph. A ripple turns the look aside, more so for what stands further off.
fn shore(p: vec3<f32>, w: vec2<f32>, dist: f32) -> vec4<f32> {
    if (weather.mirror.y != 1.0 || abs(p.y - weather.mirror.x) > 0.05) { return vec4<f32>(0.0); }
    let along = normalize(p.xz - view.world_position.xz + vec2<f32>(0.0, 0.0001));
    let flat = normalize(p - view.world_position);
    let far = clamp(dist * 0.6, 4.0, 60.0);
    // Ripples finer than a pixel draw everything out towards us.
    let fine = 0.012 * smoothstep(8.0, 120.0, dist) + 0.002;
    var sum = vec4<f32>(0.0);
    for (var i = 0; i < 4; i++) {
        let tilt = w + along * (f32(i) - 1.5) * fine;
        let n = normalize(vec3<f32>(-tilt.x, 1.0, -tilt.y));
        // Where that look ends, below the water as we see it.
        let up = reflect(flat, n);
        let seen = vec3<f32>(up.x, -abs(up.y) - 0.004, up.z);
        let clip = view.clip_from_world * vec4<f32>(p + seen * far, 1.0);
        let uv = clip.xy / clip.w * vec2<f32>(0.5, -0.5) + 0.5;
        // The sun itself comes as glitter, further down.
        let one = textureSampleLevel(mirror, photo_sampler, clamp(uv, vec2<f32>(0.002), vec2<f32>(0.998)), 0.0);
        sum += vec4<f32>(one.rgb * min(1.0, 2.0 / max(max(one.r, max(one.g, one.b)), 0.001)), one.a);
    }
    return sum * 0.25;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let p = in.world_position.xz;
    let t = globals.time;
    let to_eye = view.world_position - in.world_position.xyz;
    let dist = length(to_eye);
    let V = to_eye / dist;
    // Gusts darken some of it; the rest lies nearly still.
    let gust = 0.35 + 0.65 * smoothstep(-0.4, 0.8, sin(p.x * 0.013 + p.y * 0.007 + t * 0.05) + sin(p.y * 0.021 - p.x * 0.009));
    var w = slope(p * 0.35 + vec2<f32>(t * 0.25, t * 0.16)) * 0.05
        + slope(vec2<f32>(p.x * 0.8 - p.y * 0.6, p.x * 0.6 + p.y * 0.8) * 1.1 - vec2<f32>(t * 0.5, t * 0.3)) * 0.05
        + slope(p * 3.1 + vec2<f32>(t * 0.9, t * -0.7)) * 0.04 / (1.0 + dist * 0.01);
    if (weather.ring.w > 0.0) { w += ring(p) / gust; }
    let n = normalize(vec3<f32>(-w.x * gust, 1.0, -w.y * gust));
    var R = reflect(-V, n);
    R.y = abs(R.y) + 0.004;
    R = normalize(R);
    let F = 0.02 + 0.98 * power(1.0 - max(dot(n, V), 0.0), 5.0);
    let stands = shore(in.world_position.xyz, w * gust, dist);
    let hidden = clamp(stands.a, 0.0, 1.0);
    var c = mix(vec3<f32>(0.018, 0.032, 0.036) * left(), sky(R) * (1.0 - hidden), clamp(F, 0.0, 1.0));
    // The far shore's windows, drawn out towards us by the ripples.
    if (night() > 0.35) {
        let window = windows(atan2(-V.x, V.z) + w.x * 0.05);
        c += mix(vec3<f32>(1.5, 0.72, 0.22), vec3<f32>(1.3, 1.0, 0.62), window.z) * window.x * F * 0.35 * smoothstep(0.10, 0.0, V.y) * (0.5 + 0.5 * step(0.45, hash(floor(p * 0.9))));
    }
    // Glitter: ripples too small to draw tilt the sun into view.
    let H = halfway(V, SUN);
    let spread = 0.0022 + 0.004 * gust;
    let tilt = length(H.xz / H.y - vec2<f32>(-w.x, -w.y) * -0.5 * gust);
    let sparkle = 0.35 + 1.5 * step(0.72, hash(floor(p * 2.2) + floor(t * 7.0)));
    c += sun_light() * exp(-tilt * tilt / spread) * 1.1 * F * mix(1.0, sparkle, smoothstep(14.0, 50.0, dist) * (1.0 - smoothstep(60.0, 260.0, dist)));
    if (weather.ahead.w > 0.0) {
        c = mix(c, (sky_light(vec3<f32>(0.0, 1.0, 0.0)) + sun_light() / PI * SUN.y) * 0.8, foam(p, t));
    }
    // The mirrored shore has its haze already, all the way from there.
    let air = haze(in.world_position.xyz);
    return vec4<f32>(exposed(c * air.a + air.rgb * (1.0 - hidden * F)) + max(stands.rgb, vec3<f32>(0.0)) * F, 1.0);
}
