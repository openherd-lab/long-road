// The light of a lighthouse. normal.x: 1 the lamp, 2 a beam (y: which of the two), 3 its path on the
// water (y: how high the lamp hangs over it), 4 a lit window. uv: along 0 to 1, and across -1 to 1.
import bevy_pbr::render::{forward_io::{Vertex, decompress_vertex}, mesh_functions, mesh_view_bindings::{view, globals}, view_transformations::position_world_to_clip};
import long_detour::look::light::{exposed, haze, night, cloud, PI};
import long_detour::look::sums::power;

/// Seconds for a whole turn. The clock starts anew every hour, so this must go into 3600.
const TURN: f32 = 24.0;
/// How far one sees a beam, metres.
const LONG: f32 = 260.0;
const WARM: vec3<f32> = vec3<f32>(1.0, 0.86, 0.58);

struct Light {
    @builtin(position) position: vec4<f32>,
    @location(0) at: vec2<f32>,
    @location(1) kind: f32,
    @location(2) bright: f32,
    @location(3) world: vec3<f32>,
}

fn beam(half_: f32) -> vec3<f32> {
    let a = (globals.time / TURN + half_ * 0.5) * 2.0 * PI;
    return normalize(vec3<f32>(sin(a), -0.012, cos(a)));
}

/// How much of the lamp one gets at `eye`: a glow always, and more as a beam comes by, over seconds.
fn seen(lamp: vec3<f32>, eye: vec3<f32>) -> f32 {
    let to = normalize(eye - lamp);
    let near = abs(dot(to.xz, beam(0.0).xz));
    return 0.22 + 0.78 * power(near, 9.0);
}

@vertex
fn vertex(packed: Vertex) -> Light {
    var out: Light;
    let v = decompress_vertex(packed, packed.instance_index);
    let world = mesh_functions::get_world_from_local(packed.instance_index);
    var p = mesh_functions::mesh_position_local_to_world(world, vec4<f32>(v.position, 1.0)).xyz;
    let eye = view.world_position;
    let dark = max(smoothstep(0.35, 0.7, night()), 0.7 * smoothstep(0.6, 1.0, cloud()));
    out.at = v.uv;
    out.kind = v.normal.x;
    out.bright = dark;
    if (v.normal.x < 1.5) {
        let to = eye - p;
        let far = length(to);
        let right = normalize(vec3<f32>(to.z, 0.0, -to.x));
        let up = normalize(cross(to, right));
        out.at.x = v.uv.x * 2.0 - 1.0;
        out.bright *= seen(p, eye);
        // Never less than some pixels wide.
        let size = 2.2 + far * 0.012;
        p += (right * out.at.x + up * out.at.y) * size + to / far * 1.3;
    } else if (v.normal.x < 2.5) {
        let along = beam(v.normal.y);
        let far = v.uv.x * v.uv.x * LONG;
        p += along * (0.4 + far);
        let to = normalize(eye - p);
        let across = cross(along, to);
        // Looked at end on, it's the lamp one sees.
        out.bright *= smoothstep(0.04, 0.35, length(across)) * (0.65 + 0.35 * dot(along, to));
        p += normalize(across) * v.uv.y * (0.5 + far * 0.034);
    } else if (v.normal.x < 3.5) {
        let to = vec3<f32>(eye.x - p.x, 0.0, eye.z - p.z);
        let flat_ = length(to);
        let high = max(eye.y - p.y, 0.3);
        let lamp = v.normal.y;
        out.bright *= seen(p + vec3<f32>(0.0, lamp, 0.0), eye);
        p += to * (0.03 + 0.95 * v.uv.x);
        // Brightest where still water would mirror the lamp; ripples draw it out both ways.
        let here = 0.03 + 0.95 * v.uv.x;
        let tilt = lamp / (here * flat_) - high / ((1.0 - here) * flat_);
        out.bright *= exp(-tilt * tilt * 160.0);
        let side = vec3<f32>(to.z, 0.0, -to.x) / flat_;
        p += side * v.uv.y * (0.3 + 0.016 * (1.0 - here) * flat_) + vec3<f32>(0.0, 0.02, 0.0);
    }
    if (dark < 0.01) { p = eye; }
    out.bright *= haze(p).a;
    out.world = p;
    out.position = position_world_to_clip(p);
    if (v.normal.x > 2.5) { out.position.z *= 1.004; }
    return out;
}

@fragment
fn fragment(in: Light) -> @location(0) vec4<f32> {
    var c = vec3<f32>(0.0);
    if (in.kind < 1.5) {
        let r = length(in.at);
        let edge = max(1.0 - r, 0.0);
        c = WARM * (5.0 * smoothstep(0.17, 0.05, r) + 0.10 * edge * edge * edge / (0.02 + r * r));
    } else if (in.kind < 2.5) {
        let body = 1.0 - in.at.y * in.at.y;
        let far = in.at.x * in.at.x;
        c = WARM * body * body * (0.42 / (1.0 + 7.0 * far)) * (1.0 - far) * (1.0 + 0.8 * cloud());
    } else if (in.kind < 3.5) {
        let t = globals.time;
        let p = in.world.xz;
        // Finer up close; far off it's one calm streak.
        let far = distance(p, view.world_position.xz);
        let waves = sin(dot(p, vec2<f32>(3.9, 5.1)) + t * 1.9 + 2.2 * sin(dot(p, vec2<f32>(-2.3, 1.7)) + t * 1.1))
            + sin(dot(p, vec2<f32>(-6.7, 4.3)) + t * 2.6 + 1.7 * sin(dot(p, vec2<f32>(1.3, 2.9)) - t * 0.9));
        let ripple = mix(smoothstep(-0.2, 1.7, waves), 0.45, smoothstep(30.0, 120.0, far));
        let body = max(1.0 - in.at.y * in.at.y, 0.0);
        c = WARM * body * body * (0.06 + 0.9 * ripple) * 0.8 * smoothstep(1.5, 14.0, far);
    } else {
        // A cross of wood in front of the lamp in the room.
        let bars = smoothstep(0.05, 0.12, abs(in.at.x)) * smoothstep(0.03, 0.08, abs(in.at.y));
        c = vec3<f32>(1.0, 0.52, 0.17) * bars * (0.8 - 0.25 * length(in.at));
    }
    return vec4<f32>(exposed(c * in.bright), 0.0);
}
