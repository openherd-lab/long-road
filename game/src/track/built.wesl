// The race track's buildings, rails and fences, see surface.rs. A corner's colour is its paint, and the
// colour's fourth number says which stuff it is and, behind the
// point, how much of the sky it sees, from light.rs.
import bevy_pbr::render::{mesh_functions, forward_io::{Vertex, decompress_vertex}, mesh_view_bindings::view, view_transformations::position_world_to_clip};
import long_detour::look::light::{SUN, PI, exposed, sunshine, sun_light, sky_light, horizon, hazed, lamps, wet};
import long_detour::look::sums::{halfway, power};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var photo: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var photo_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var bumps: texture_2d_array<f32>;

const BOARD: i32 = 4;
const NET: i32 = 6;
const RAIL: i32 = 7;
const WOOD: i32 = 11;
const LAMP: i32 = 12;
const GLASS: i32 = 13;

struct Out {
    @builtin(position) position: vec4<f32>,
    @location(0) world: vec4<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) paint: vec3<f32>,
    @location(4) @interpolate(flat) stuff: i32,
    /// How much of the sky it sees.
    @location(5) open: f32,
}

@vertex
fn vertex(packed: Vertex) -> Out {
    var out: Out;
    let v = decompress_vertex(packed, packed.instance_index);
    let world = mesh_functions::get_world_from_local(packed.instance_index);
    out.world = mesh_functions::mesh_position_local_to_world(world, vec4<f32>(v.position, 1.0));
    out.normal = mesh_functions::mesh_normal_local_to_world(v.normal, packed.instance_index);
    out.uv = v.uv;
    out.paint = v.color.rgb;
    out.stuff = i32(v.color.a);
    out.open = (fract(v.color.a) - 0.05) / 0.9;
    out.position = position_world_to_clip(out.world.xyz);
    return out;
}

/// The normal with the photograph's bumps, without tangents in the mesh (Mikkelsen).
fn bumped(N: vec3<f32>, b: vec2<f32>, dpx: vec3<f32>, dpy: vec3<f32>, dux: vec2<f32>, duy: vec2<f32>) -> vec3<f32> {
    let a = cross(dpy, N);
    let c = cross(N, dpx);
    let T = a * dux.x + c * duy.x;
    let B = a * dux.y + c * duy.y;
    let k = inverseSqrt(max(max(dot(T, T), dot(B, B)), 1e-12));
    return normalize(N * sqrt(max(1.0 - dot(b, b), 0.05)) + (T * b.x - B * b.y) * k);
}

@fragment
fn fragment(in: Out) -> @location(0) vec4<f32> {
    let layer = min(in.stuff, WOOD);
    let dux = dpdx(in.uv);
    let duy = dpdy(in.uv);
    let c = textureSampleGrad(photo, photo_sampler, in.uv, layer, dux, duy);
    let b = textureSampleGrad(bumps, photo_sampler, in.uv, layer, dux, duy).xyz;
    // Old rain and dust, in patches of many metres, so that no two stretches are the same.
    let old = textureSampleGrad(photo, photo_sampler, in.uv.yx * 0.13 + 0.37, 1, dux.yx * 0.13, duy.yx * 0.13).g * 4.63;
    let dpx = dpdx(in.world.xyz);
    let dpy = dpdy(in.world.xyz);
    if (in.stuff == LAMP) { return vec4<f32>(exposed(hazed(in.paint, in.world.xyz)), 1.0); }

    let V = normalize(view.world_position - in.world.xyz);
    var N = normalize(in.normal);
    if (dot(N, V) < 0.0) { N = -N; }
    var n = N;
    var base = in.paint;
    var r = 0.08;
    if (in.stuff != GLASS) {
        n = bumped(N, b.xy * 2.0 - 1.0, dpx, dpy, dux, duy);
        // Mid grey in the picture is the paint as it is; a board brings its own.
        base *= c.rgb * select(4.63, 1.0, (in.stuff >= BOARD && in.stuff < NET) || in.stuff > RAIL) * mix(1.0, old, 0.45);
        r = b.z;
        // Washed by the rain: no more than a trace of its rust.
        if (in.stuff == RAIL) { base = mix(base, in.paint * vec3<f32>(0.9, 1.0, 1.12), 0.6) * 0.65; }
    }
    // Water darkens what it soaks into, and lies as a film on what looks up.
    let soaked = wet() * smoothstep(-0.3, 0.4, N.y);
    base *= 1.0 - soaked * select(0.12, 0.38, in.stuff == 0);
    r = mix(r, r * 0.45, soaked * (0.4 + 0.6 * max(N.y, 0.0)));

    let sun = sunshine(in.world, N, in.position.xy, 1.0);
    let nl = max(dot(n, SUN), 0.0);
    let nv = max(dot(n, V), 0.03);
    // Light also comes round by way of what stands nearby, so half shade isn't quite as dark as the sky alone would leave it.
    let shade = in.open * mix(in.open, 1.0, 0.45);
    var light = base * (sun_light() * sun * nl / PI + sky_light(n) * shade + lamps(in.world.xyz, n));
    let H = halfway(V, SUN);
    let a2 = power(max(r, 0.12), 4.0);
    let nh = max(dot(n, H), 0.0);
    let q = nh * nh * (a2 - 1.0) + 1.0;
    let F = 0.04 + 0.96 * power(1.0 - max(dot(V, H), 0.0), 5.0);
    light += sun_light() * sun * nl * min(a2 / (PI * q * q) * F * 0.25 / max(nv, 0.25), 3.0);
    let R = reflect(-V, n);
    let smooth_ = 1.0 - r;
    // What sees no sky mirrors none.
    let open = smoothstep(0.05, 0.75, in.open);
    // Level with the ground a wall mirrors what stands across the track, not the sky. Zinc mirrors more than paint.
    let across = mix(select(0.08, 0.2, in.stuff == RAIL), 1.0, smoothstep(0.2, 0.65, R.y));
    let front = select(0.04, 0.16, in.stuff == RAIL);
    light += horizon(normalize(vec3<f32>(R.x, max(R.y, 0.03), R.z))) * (front + (max(smooth_, front) - front) * power(1.0 - nv, 5.0)) * (0.3 + smooth_) * open * across;
    let alpha = select(1.0, c.a, in.stuff == NET);
    return vec4<f32>(exposed(hazed(max(light, vec3<f32>(0.0)), in.world.xyz)), alpha);
}
