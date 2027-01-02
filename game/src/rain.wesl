// Falling rain: every drop is a streak in a box that goes with the camera, and comes in again on
// the other side when it leaves. position: where in the box, 0 to 1. uv: which corner of the streak.
import bevy_pbr::render::{forward_io::Vertex, mesh_view_bindings::{view, globals}, view_transformations::position_world_to_clip};
import long_detour::look::light::{exposed};

struct Now {
    /// How the camera moves, m/s; how much rain, 0 to 1.
    going: vec4<f32>,
    /// How the drops fall, m/s; the light on them.
    falling: vec4<f32>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<storage, read> now: Now;

/// Seconds.
const MOMENT: f32 = 0.024;
/// How much a streak hides when one stands still.
const HIDES: f32 = 0.34;
const BOX: vec3<f32> = vec3<f32>(26.0, 13.0, 26.0);

struct Streak {
    @builtin(position) position: vec4<f32>,
    @location(0) across: f32,
    @location(1) along: f32,
    @location(2) strength: f32,
}

@vertex
fn vertex(v: Vertex) -> Streak {
    var out: Streak;
    let seed = v.position;
    // Not all fall alike.
    let own = 0.85 + 0.3 * fract(seed.x * 57.0 + seed.z * 31.0);
    let fall = now.falling.xyz * own;
    let at = fract(seed + (fall * globals.time - view.world_position) / BOX) - 0.5;
    let middle = view.world_position + at * BOX;
    // What the eye sees in a moment.
    let streak = (fall - now.going.xyz) * MOMENT;
    // A drop gives the same light however far it gets in that moment: a longer streak is fainter.
    let spread = sqrt(length(fall) * MOMENT / max(length(streak), 0.0001));
    let to_eye = view.world_position - middle;
    let dist = length(to_eye);
    let side = normalize(cross(streak, to_eye) + vec3<f32>(0.0001, 0.0, 0.0));
    // Never finer than a pixel, but fainter instead.
    let pixel = dist * 2.0 / (view.clip_from_view[1][1] * view.main_pass_viewport.w);
    let wide = max(0.0045, pixel * 0.7);
    let p = middle + streak * (v.uv.y - 0.5) + side * wide * v.uv.x;
    out.position = position_world_to_clip(p);
    out.across = v.uv.x;
    out.along = v.uv.y;
    let edge = 1.0 - smoothstep(0.34, 0.5, max(abs(at.x), abs(at.z)));
    out.strength = edge * smoothstep(1.0, 2.6, dist) * min(0.0045 / wide * 1.8, 1.0) * min(spread, 1.0) * HIDES;
    if (fract(seed.y * 91.0 + seed.x * 13.0) > now.going.w) { out.position = vec4<f32>(0.0, 0.0, -1.0, 1.0); }
    return out;
}

@fragment
fn fragment(in: Streak) -> @location(0) vec4<f32> {
    let soft = max(1.0 - in.across * in.across, 0.0) * smoothstep(0.0, 0.3, in.along) * smoothstep(1.0, 0.7, in.along);
    return vec4<f32>(exposed(vec3<f32>(0.80, 0.86, 1.0) * now.falling.w), soft * in.strength);
}
