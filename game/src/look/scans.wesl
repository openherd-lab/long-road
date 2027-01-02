// Scanned rocks and plants close to the road, see scans.rs. The tag: sun past the hills, a shade of its
// own, sun past the woods.
import bevy_pbr::render::{mesh_functions, forward_io::{Vertex, decompress_vertex}, mesh_view_bindings::view, view_transformations::position_world_to_clip};
import long_detour::look::{light::{SUN, PI, exposed, sunshine, sun_light, sky_light, horizon, hazed, lamps, wet, weather}, crown::{wind, gives_way}};
import long_detour::look::sums::{halfway, power};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var photo: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var photo_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var bumps: texture_2d_array<f32>;
/// Light through it, 0 for a stone; how far it sways; how far off it's gone; how much brighter than
/// its photograph.
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var<uniform> form: vec4<f32>;

struct Out {
    @builtin(position) position: vec4<f32>,
    @location(0) world: vec4<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    /// Sun past the hills, past the woods, its shade, and how high above its foot, metres.
    @location(3) tag: vec4<f32>,
    /// A plant's own shade: darker at its foot and within.
    @if(VERTEX_COLORS)
    @location(4) shade: vec3<f32>,
}

/// How much of its height a plant keeps that stands between the eye and your car. The camera at a crash and
/// in the slow replay stands as low as a fern, and one of those would hide the whole wreck. From a
/// person's height, or from the camera behind the car, next to nothing has to go.
fn below_sight(root: vec3<f32>) -> f32 {
    let eye = weather.eye.xyz;
    let to = weather.car.xyz - eye;
    let far = length(to.xz);
    if (far < 2.5 || far > 14.0) { return 1.0; }
    let along = clamp(dot(root.xz - eye.xz, to.xz) / (far * far), 0.0, 1.0);
    let aside = distance(root.xz, eye.xz + to.xz * along);
    // What one looks at on a car begins a little above the ground.
    let sight = mix(eye.y - 0.45, weather.car.y + 0.25, along);
    let fits = clamp((sight - root.y) / TALL, 0.15, 1.0);
    return mix(fits, 1.0, smoothstep(1.3, 2.6, aside));
}
/// A tall fern or flower, metres.
const TALL: f32 = 1.3;

@vertex
fn vertex(packed: Vertex) -> Out {
    var out: Out;
    let v = decompress_vertex(packed, packed.instance_index);
    let world = mesh_functions::get_world_from_local(packed.instance_index);
    let root = world[3].xyz;
    var p = mesh_functions::mesh_position_local_to_world(world, vec4<f32>(v.position, 1.0));
    // It grows out of the ground as we come near, over the last fifth of the way.
    let there = smoothstep(form.z, form.z * 0.8, distance(weather.eye.xyz, root));
    if (form.x > 0.0) { p.y = root.y + (p.y - root.y) * below_sight(root); }
    let high = p.y - root.y;
    p = vec4<f32>(mix(root - vec3<f32>(0.0, 0.05, 0.0), p.xyz, there), 1.0);
    let sway = wind(p.xyz) * form.y * max(high, 0.0);
    p.x += sway;
    p.z += sway * 0.5;
    // A plant goes down under the car and leans away from its doors.
    if (form.x > 0.0) { p = vec4<f32>(gives_way(p.xyz, root), 1.0); }
    let tag = mesh_functions::get_tag(packed.instance_index);
    out.tag = vec4<f32>(f32(tag & 255u) / 255.0, f32((tag >> 16u) & 255u) / 255.0, f32((tag >> 8u) & 255u) / 100.0, high);
    out.world = p;
    out.normal = mesh_functions::mesh_normal_local_to_world(v.normal, packed.instance_index);
    out.uv = v.uv;
    @if(VERTEX_COLORS)
    out.shade = v.color.rgb;
    out.position = position_world_to_clip(p.xyz);
    return out;
}

/// The normal with the photograph's bumps, without tangents in the mesh (Mikkelsen).
fn bumped(N: vec3<f32>, b: vec2<f32>, dpx: vec3<f32>, dpy: vec3<f32>, dux: vec2<f32>, duy: vec2<f32>) -> vec3<f32> {
    let a = cross(dpy, N);
    let c = cross(N, dpx);
    let T = a * dux.x + c * duy.x;
    let B = a * dux.y + c * duy.y;
    let k = inverseSqrt(max(max(dot(T, T), dot(B, B)), 1e-12));
    // The photograph's v goes down, its normal's y up.
    return normalize(N * sqrt(max(1.0 - dot(b, b), 0.05)) + (T * b.x - B * b.y) * k);
}

@fragment
fn fragment(in: Out, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    let leaf = form.x > 0.0;
    let c = textureSample(photo, photo_sampler, in.uv, 0);
    let b = textureSample(bumps, photo_sampler, in.uv, 0);
    let dpx = dpdx(in.world.xyz);
    let dpy = dpdy(in.world.xyz);
    let dux = dpdx(in.uv);
    let duy = dpdy(in.uv);
    let edge = max(fwidth(c.a), 0.0001);
    var alpha = 1.0;
    if (leaf) { alpha = clamp((c.a - 0.45) / edge + 0.5, 0.0, 1.0); }
    if (alpha < 0.02) { discard; }

    let V = normalize(view.world_position - in.world.xyz);
    var N = normalize(in.normal);
    if (leaf) {
        if (dot(N, V) < 0.0) { N = -N; }
        // Many small leaves together are lit as one bush is, not each by itself.
        N = normalize(N + vec3<f32>(0.0, 1.1, 0.0));
    }
    let n = bumped(N, b.xy * 2.0 - 1.0, dpx, dpy, dux, duy);
    let soaked = wet();
    var base = c.rgb * in.tag.z * form.w;
    @if(VERTEX_COLORS)
    base *= in.shade;
    var r = b.z;
    // Stones drink the rain and darken; on leaves it lies as a film.
    if (leaf) { base *= 1.5 * mix(vec3<f32>(1.0), vec3<f32>(0.82, 0.92, 0.72), soaked); r = mix(r, r * 0.6, soaked); } else {
        // Moss on what looks up, and grass grown up its foot.
        let fuzz = c.g * 2.0 - 0.5;
        let moss = clamp(smoothstep(0.55, 0.95, n.y + fuzz * 0.5) * 0.65 + smoothstep(0.30, 0.02, in.tag.w + fuzz * 0.15), 0.0, 1.0);
        // Granite, whatever colour the scan's had.
        base = mix(vec3<f32>(dot(base, vec3<f32>(0.35, 0.5, 0.15))), base, 0.22) * vec3<f32>(0.98, 1.0, 1.02);
        base = mix(base * 1.25, vec3<f32>(0.085, 0.125, 0.030) * (0.55 + 1.6 * c.g), moss * 0.85);
        r = mix(r, 0.95, moss);
        base *= 1.0 - 0.36 * soaked; r = mix(r, r * 0.55, soaked); }

    let sun = in.tag.x * sunshine(in.world, N, in.position.xy, in.tag.y);
    let nl = dot(n, SUN);
    let nv = max(dot(n, V), 0.03);
    // Close to the ground there's less sky.
    let open = 0.45 + 0.55 * smoothstep(-0.02, 0.35, in.tag.w);
    var front_ = max(nl, 0.0);
    if (leaf) { front_ = max(nl * 0.7 + 0.3, 0.0) + form.x * (0.3 + 1.6 * power(max(dot(-V, SUN), 0.0), 4.0)); }
    var light = base * (sun_light() * sun * front_ / PI + sky_light(n) * open + lamps(in.world.xyz, select(n, V, leaf)));

    let H = halfway(V, SUN);
    let a2 = power(max(r, 0.12), 4.0);
    let nh = max(dot(n, H), 0.0);
    let q = nh * nh * (a2 - 1.0) + 1.0;
    let F = 0.04 + 0.96 * power(1.0 - max(dot(V, H), 0.0), 5.0);
    light += sun_light() * sun * max(nl, 0.0) * min(a2 / (PI * q * q) * F * 0.25 / max(nv, 0.25), 3.0);
    let R = reflect(-V, n);
    let smooth_ = 1.0 - r;
    light += horizon(normalize(vec3<f32>(R.x, max(R.y, 0.03), R.z))) * (0.04 + (max(smooth_, 0.04) - 0.04) * power(1.0 - nv, 5.0)) * (0.3 + smooth_) * open * select(1.0, 0.35, leaf);
    return vec4<f32>(exposed(hazed(max(light, vec3<f32>(0.0)), in.world.xyz)), alpha);
}
