// The windows of a car, as Bevy draws them, and cracked once the car was hit hard enough.
import bevy_pbr::render::{
    mesh_functions,
    mesh_view_bindings::globals,
    forward_io::{Vertex, VertexOutput, FragmentOutput, decompress_vertex},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    view_transformations::position_world_to_clip,
};
import long_detour::look::around::skyline;
import long_detour::look::surroundings::{is_seen, seen};
import long_detour::look::bent::{bend, bent, hurt, moved};

/// How far, in metres, the end of a car goes in before its big window cracks, and how much further
/// until it's all white. A door gives less, and its window is of the kind that crumbles.
const END: vec2<f32> = vec2<f32>(0.15, 0.35);
const DOOR: vec2<f32> = vec2<f32>(0.07, 0.10);

/// How much longer the big windows are than they're high.
const LEANS: f32 = 2.0;
/// The kinds of windows.
const WINDSCREEN: f32 = 0.0;
const OTHER: f32 = 1.0;
const SIDE: f32 = 2.0;

/// Where the wipers turn, on the windscreen, and how long they are, metres.
const PIVOTS: array<vec2<f32>, 2> = array<vec2<f32>, 2>(vec2<f32>(-0.45, -0.33), vec2<f32>(0.08, -0.33));
const REACH: f32 = 0.57;
/// At rest they lie to the right; from there they go up and over. Radians, 0 is up.
const REST: f32 = 1.63;
const OVER: f32 = 1.95;
/// Seconds for up and back, as in glass.rs.
const SWEEP: f32 = 1.3;

/// How badly a pane is cracked, 0 to 1, and how far to the side it was hit.
fn cracked(car: u32, pane: vec4<f32>) -> vec2<f32> {
    if (pane.z > 0.5) {
        let door = moved(car, vec3<f32>(bent.high.x * pane.w, 0.7, pane.x)).xyz;
        return vec2<f32>(clamp((length(door) - DOOR.x) / DOOR.y, 0.0, 1.0), 0.0);
    }
    let end = select(bent.low.z, bent.high.z, pane.w > 0.0);
    let left = length(moved(car, vec3<f32>(-0.6, 0.7, end)).xyz);
    let middle = length(moved(car, vec3<f32>(0.0, 0.7, end)).xyz);
    let right = length(moved(car, vec3<f32>(0.6, 0.7, end)).xyz);
    let most = max(middle, max(left, right));
    return vec2<f32>(clamp((most - END.x) / END.y, 0.0, 1.0), (right - left) / max(most, 0.01));
}

@vertex
fn vertex(packed: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let i = packed.instance_index;
    let v = decompress_vertex(packed, i);
    let metal = bend(i, v.position, v.normal, vec4<f32>(1.0));
    let world = mesh_functions::get_world_from_local(i);
    out.world_position = mesh_functions::mesh_position_local_to_world(world, vec4<f32>(metal.position, 1.0));
    out.world_normal = mesh_functions::mesh_normal_local_to_world(metal.normal, i);
    out.position = position_world_to_clip(out.world_position.xyz);
    // The mesh says, as its colour, which pane this is: see `pane` in car_body/shape.rs.
    let pane = v.color;
    let tag = hurt(i);
    var hit = vec2<f32>(0.0);
    if (tag > 0u) { hit = cracked((tag & 255u) - 1u, pane); }
    let along = select(v.position.x, v.position.z, pane.z > 0.5) - pane.x;
    // The big ones lean: longer than they are high.
    let up = (v.position.y - pane.y) * select(LEANS, 1.0, pane.z > 0.5);
    // One in the middle of the car is wide enough to be hit on one side; the one in front has wipers.
    let whole = abs(pane.x) < 0.01;
    var kind = select(OTHER, WINDSCREEN, whole && pane.w < 0.0);
    if (pane.z > 0.5) { kind = SIDE; }
    out.color = vec4<f32>(along, up, hit.x, kind * 10.0 + select(0.0, 0.3 * hit.y, whole));
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = i;
    return out;
}

fn dice(at: vec2<f32>) -> vec2<f32> {
    let p = fract(at.xyx * vec3<f32>(0.1031, 0.1030, 0.0973));
    let q = p + dot(p, p.yzx + 33.33);
    return fract((q.xx + q.yz) * q.zy);
}

/// 1 on a line, 0 beside it. One thinner than a pixel gets fainter instead of flickering.
fn line(away: f32, width: f32, pixel: f32) -> f32 {
    return (1.0 - smoothstep(0.3, 1.0, away / max(width, pixel))) * min(0.25 + width / pixel, 1.0);
}

/// Goes from side to side in straight pieces, -1 to 1.
fn jagged(which: f32, along: f32) -> f32 {
    let i = floor(along);
    let a = dice(vec2<f32>(which + 3.0, i)).x;
    let b = dice(vec2<f32>(which + 3.0, i + 1.0)).x;
    return mix(a, b, along - i) * 2.0 - 1.0;
}

/// Cracks outward, `count` of them all round, no two alike.
fn spokes(turn: f32, r: f32, count: f32, reach: f32, pixel: f32) -> f32 {
    let nearest = round(turn * count);
    let which = nearest % count;
    let own = dice(vec2<f32>(which, count));
    // Metres to the side: more the further out, never into its neighbour.
    let bow = (own.x - 0.5) * 0.5 + 0.15 * jagged(which + count, r * 15.0);
    let away = abs(turn * count - nearest - bow * smoothstep(0.0, 0.12, r)) * r * 6.28318 / count;
    let far = reach * (0.35 + 0.9 * own.y * own.y);
    return line(away, 0.0011, pixel) * (1.0 - smoothstep(far * 0.8, far, r)) * (0.55 + 0.45 * own.x);
}

/// Laminated glass: long cracks from where it was hit, and short pieces of ring between them.
fn web(p: vec2<f32>, bad: f32, pixel: f32) -> f32 {
    let r = length(p);
    let turn = atan2(p.y, p.x) / 6.28318 + 0.5;
    let reach = 0.35 + 1.1 * bad;
    let long = max(spokes(turn, r, 13.0, reach, pixel), spokes(turn, r, 29.0, reach * 0.55, pixel));
    // The rings: straight from crack to crack, further apart the further out, many of them missing.
    let part = floor(turn * 21.0);
    let slant = (dice(vec2<f32>(part, 5.0)) - 0.5) * vec2<f32>(1.0, 1.4);
    let rings = sqrt(r) * 13.0 + slant.x + slant.y * (turn * 21.0 - part - 0.5);
    let which = round(rings);
    let there = step(dice(vec2<f32>(part, which + 11.0)).x, 0.75 - r / reach);
    let ring = there * line(abs(rings - which) * 2.0 * sqrt(max(r, 0.001)) / 13.0, 0.0009, pixel);
    // Ground to crumbs in the middle.
    let ground = 1.0 - smoothstep(0.02, 0.05 + 0.13 * bad, r + 0.03 * jagged(1.0, turn * 24.0));
    var crushed = 0.0;
    if (ground > 0.0) { crushed = ground * crumbs(p * 1.8, pixel * 1.8); }
    let haze = 0.10 * bad * (1.0 - smoothstep(0.0, reach * 0.7, r));
    return clamp(max(max(long, 0.8 * ring), crushed) + haze, 0.0, 1.0);
}

/// Hardened glass goes all at once, into crumbs that still hang together.
fn crumbs(p: vec2<f32>, pixel: f32) -> f32 {
    const EACH: f32 = 0.022;
    let at = p / EACH;
    let cell = floor(at);
    var near = vec2<f32>(9.0);
    for (var i = 0u; i < 9u; i++) {
        let c = cell + vec2<f32>(f32(i % 3u), f32(i / 3u)) - 1.0;
        let d = distance(at, c + dice(c + 40.0));
        near = select(vec2<f32>(near.x, min(near.y, d)), vec2<f32>(d, near.x), d < near.x);
    }
    return 0.35 + 0.5 * line((near.y - near.x) * 0.5 * EACH, 0.0016, pixel);
}

/// How long ago a wiper was here, in seconds, and how much of one is here now, 0 to 1.
fn wiped(p: vec2<f32>, pixel: f32) -> vec2<f32> {
    let now = bent.glass.x;
    let at = REST - OVER * (0.5 - 0.5 * cos(6.28318 * min(now, 1.0)));
    var since = 99.0;
    var arm = 0.0;
    for (var i = 0u; i < 2u; i++) {
        let d = p - PIVOTS[i];
        let r = length(d);
        let turn = atan2(d.x, d.y);
        let away = r * sin(turn - at);
        // The blade, and the arm that holds it, which is wider at its foot.
        let wide = select(0.0035, 0.009 - 0.012 * r, r < 0.28);
        if (cos(turn - at) > 0.0 && r < REACH) { arm = max(arm, 1.0 - smoothstep(wide, wide + pixel, abs(away))); }
        let share = (REST - turn) / OVER;
        if (share < 0.0 || share > 1.0 || r < 0.06 || r > REACH) { continue; }
        // It comes by twice in each sweep: on its way up, and on its way back.
        let first = acos(1.0 - 2.0 * share) / 6.28318;
        var ago = now - (1.0 - first);
        if (ago < 0.0) { ago = now - first; }
        if (ago < 0.0) { ago = now + bent.glass.w - (1.0 - first); }
        since = min(since, ago * SWEEP);
    }
    return vec2<f32>(since, arm);
}

/// Drops on the outside, seen from inside: how much of one is here, and how light it is there. Each
/// shows the world upside down: the sky below, the dark land above. Only those that have landed
/// since the glass was wiped.
fn drops(p: vec2<f32>, since: f32, pixel: f32) -> vec2<f32> {
    const EACH: f32 = 0.022;
    const STAYS: f32 = 5.0;
    let wet = bent.glass.y;
    var found = vec2<f32>(0.0);
    let cell = floor(p / EACH);
    let turn = globals.time / STAYS + dice(cell).x;
    let own = dice(cell + 17.0 * (floor(turn) % 64.0) + 3.0);
    let more = dice(cell.yx + 11.0 * (floor(turn) % 64.0) + 9.0);
    let age = fract(turn);
    if (more.x < 0.9 * wet && age * STAYS < since) {
        let size = (0.0018 + 0.0052 * own.x * own.x) * (1.0 - smoothstep(0.8, 1.0, age));
        let q = (p - (cell + 0.3 + 0.4 * more) * EACH) / max(size, 1e-4);
        let r = length(q);
        found = vec2<f32>(1.0 - smoothstep(1.0 - pixel / max(size, 1e-4), 1.0, r), clamp(0.5 - 0.5 * q.y, 0.0, 1.0) * (1.0 - 0.5 * r * r));
    }
    // Some run up in the wind, and leave a trail.
    let row = vec2<f32>(0.034, 0.21);
    let lane = floor(p.x / row.x);
    let mine = dice(vec2<f32>(lane, 5.0));
    let y = p.y / row.y - bent.glass.z * (0.5 + mine.x) / row.y + mine.y;
    let which = dice(vec2<f32>(lane, floor(y) % 512.0) + 23.0);
    if (which.x < 0.5 * wet && since > 0.5 + 1.5 * which.y) {
        let x = (p.x / row.x - lane - 0.3 - 0.4 * which.y - 0.05 * sin(y * 19.0)) * row.x;
        let behind = (0.85 - fract(y)) * row.y;
        let head = 1.0 - smoothstep(0.8, 1.0, length(vec2<f32>(x, min(behind, 0.0) * 0.8)) / 0.0042);
        let trail = (1.0 - smoothstep(0.0, 0.12, behind)) * step(0.0, behind);
        let one = head * trail;
        if (one > found.x) { found = vec2<f32>(one, 0.35 + 0.4 * clamp(-x / 0.0042, -1.0, 1.0)); }
    }
    return found;
}

fn odd(v: vec3<f32>) -> bool {
    let b = bitcast<vec3<u32>>(v) & vec3<u32>(0x7f800000u);
    return b.x == 0x7f800000u || b.y == 0x7f800000u || b.z == 0x7f800000u;
}

@fragment
fn fragment(drawn: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var in = drawn;
    // As in bent_car.wesl: one pixel without a direction makes the whole picture black.
    if (!(dot(in.world_normal, in.world_normal) > 1e-6)) { in.world_normal = vec3<f32>(0.0, 1.0, 0.0); }
    let kind = round(in.color.w / 10.0);
    let on = in.color.xy;
    let p = on - vec2<f32>(in.color.w - kind * 10.0, 0.0);
    let bad = in.color.z;
    let pixel = max(length(fwidth(p)) * 0.7, 1e-5);
    var glass = in;
    glass.color = vec4<f32>(1.0);
    var pbr = pbr_input_from_standard_material(glass, is_front);
    if (!is_front) {
        // From inside one looks through it, not at it. The light on its cracks still comes from outside.
        pbr.material.base_color.a = 0.06;
        pbr.material.reflectance = vec3<f32>(0.1);
    }
    if (bad > 0.0) {
        var white = 0.0;
        if (kind == SIDE) { white = crumbs(p, pixel); } else { white = web(p, bad, pixel); }
        pbr.material.base_color = mix(pbr.material.base_color, vec4<f32>(0.72, 0.78, 0.78, 0.95), white);
        pbr.material.perceptual_roughness = mix(pbr.material.perceptual_roughness, 0.6, white);
    }
    var since = 99.0;
    if (kind == WINDSCREEN) {
        let wiper = wiped(on, pixel);
        since = wiper.x;
        pbr.material.base_color = mix(pbr.material.base_color, vec4<f32>(0.012, 0.012, 0.013, 1.0), wiper.y);
        pbr.material.perceptual_roughness = mix(pbr.material.perceptual_roughness, 0.7, wiper.y);
        since *= 1.0 - wiper.y;
    }
    if (!is_front && bent.glass.y > 0.0) {
        let drop = drops(on, since, pixel);
        pbr.material.base_color = mix(pbr.material.base_color, vec4<f32>(vec3<f32>(0.25 + 2.0 * drop.y), 0.55), drop.x);
    }
    let r = reflect(-pbr.V, pbr.N);
    var there = vec4<f32>(0.0);
    var yours = false;
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    yours = (mesh_functions::get_tag(in.instance_index) & 255u) == 1u;
    if (yours && is_seen()) {
        there = seen(r, vec3<f32>(0.0));
        pbr.specular_occlusion = 1.0 - there.a;
    } else {
        pbr.specular_occlusion = skyline(in.world_position.xyz, r, 1.0);
    }
    if (is_front) {
        // Seen from the side it's a mirror, and what's behind it fades.
        let mirrors = pow(1.0 - max(dot(pbr.N, pbr.V), 0.0), 3.0);
        pbr.material.base_color.a = mix(pbr.material.base_color.a, 1.0, 0.85 * mirrors);
    }
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr);
    if (is_front) {
        // What it mirrors doesn't fade with how clear the glass is.
        let mirrors = 0.04 + 0.96 * pow(1.0 - max(dot(pbr.N, pbr.V), 0.0), 5.0);
        out.color = vec4<f32>(out.color.rgb + there.rgb * mirrors / max(out.color.a, 0.1), out.color.a);
    }
    out.color = main_pass_post_lighting_processing(pbr, out.color);
    if (max(out.color.r, max(out.color.g, out.color.b)) > 2000.0) {
        out.color = vec4<f32>(3.0, 3.0, 0.0, 1.0);
    }
    if (odd(out.color.rgb)) {
        var c = vec3<f32>(0.0, 1.0, 1.0);
        if (odd(drawn.world_normal)) { c = vec3<f32>(1.0, 0.0, 1.0); }
        out.color = vec4<f32>(c * 3.0, 1.0);
    }
    return out;
}
