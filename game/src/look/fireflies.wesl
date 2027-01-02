// Fireflies: points of light that wander over the grass and blink. position: a fly's home. uv: which
// corner of its square. normal: numbers of its own, 0 to 1.
import bevy_pbr::render::{forward_io::{Vertex, decompress_vertex}, mesh_functions, mesh_view_bindings::{view, globals}, view_transformations::position_world_to_clip};
import long_detour::look::light::{exposed, haze, weather};
import long_detour::look::sums::squared;

struct Fly {
    @builtin(position) position: vec4<f32>,
    @location(0) corner: vec2<f32>,
    @location(1) glow: vec3<f32>,
}

@vertex
fn vertex(packed: Vertex) -> Fly {
    var out: Fly;
    let v = decompress_vertex(packed, packed.instance_index);
    let world = mesh_functions::get_world_from_local(packed.instance_index);
    let own = v.normal;
    let t = globals.time;
    var p = mesh_functions::mesh_position_local_to_world(world, vec4<f32>(v.position, 1.0)).xyz;
    p += vec3<f32>(
        sin(t * (0.31 + own.x * 0.3) + own.y * 40.0) * 1.3 + sin(t * 1.3 + own.z * 30.0) * 0.25,
        0.35 + own.y * 1.1 + sin(t * (0.5 + own.z * 0.4) + own.x * 50.0) * 0.35,
        cos(t * (0.27 + own.z * 0.3) + own.x * 40.0) * 1.3);
    // A slow blink: dark most of the time, and each in its own rhythm.
    let beat = fract(t * (0.16 + own.x * 0.14) + own.z);
    let lit = smoothstep(0.0, 0.10, beat) * (1.0 - smoothstep(0.34, 0.66, beat));
    let out_tonight = smoothstep(0.52, 0.85, weather.night) * (1.0 - smoothstep(0.1, 0.5, weather.cloud));
    let to = view.world_position - p;
    let dist = length(to);
    let right = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), to));
    let up = normalize(cross(to, right));
    // Never smaller than about a pixel: then dimmer instead.
    let size = max(0.075, dist * 0.0016);
    let dim = squared(0.075 / size) * 0.6 + 0.4 * (0.075 / size);
    // One right before the camera would fill the picture.
    let clear = smoothstep(1.5, 4.0, dist);
    let corner = v.uv * 2.0 - 1.0;
    out.corner = corner;
    out.glow = exposed(vec3<f32>(3.6, 4.6, 0.7) * lit * out_tonight * clear * dim * haze(p).a);
    out.position = position_world_to_clip(p + (right * corner.x + up * corner.y) * size * f32(out_tonight * lit > 0.0));
    return out;
}

@fragment
fn fragment(in: Fly) -> @location(0) vec4<f32> {
    let r = length(in.corner);
    let core = smoothstep(0.34, 0.12, r) + 0.22 * squared(max(1.0 - r, 0.0));
    return vec4<f32>(in.glow * core, 0.0);
}
