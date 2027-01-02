// Plants too far for leaves: pictures of their own models from sixteen sides (tools/far.py), which turn
// to face us. position: the foot. normal: size, which way the plant is turned. uv: corner.
// uv_b: sun at its foot and at its top, past the woods. colour: tint, sun past the hills.
//
// A picture knows how far each of its points is towards us. So between two sides it can be turned
// for real, and one side becomes the next without a jump.
import bevy_pbr::render::{forward_io::{Vertex, decompress_vertex}, mesh_functions, mesh_view_bindings::view, view_transformations::position_world_to_clip};
import long_detour::look::{light::{exposed, hazed}, crown::{Form, faraway, picture_there, partly, leafy, samples, Leaf, wind, leant, tinted, soaked, through_crown, lit}};
import long_detour::look::light::weather;

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var photo: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var photo_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var<uniform> form: Form;
/// How far towards us, how open to the sky, wood.
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var deep: texture_2d<f32>;

const TURN: f32 = 6.2831853;
const SIDES: f32 = 16.0;
/// How soon a bough that stands out is fully lit: 1 over half widths of the crown.
const RELIEF: f32 = 5.0;

struct Seen {
    @builtin(position) position: vec4<f32>,
    /// Metres of the model right of its trunk, and up.
    @location(0) at: vec2<f32>,
    @location(1) world: vec3<f32>,
    @location(2) @interpolate(flat) foot: vec3<f32>,
    /// Size, the side we look from in sixteenths of a turn, how much of it is drawn from here.
    @location(3) @interpolate(flat) how: vec3<f32>,
    @location(4) @interpolate(flat) sun: vec3<f32>,
    @location(5) @interpolate(flat) tint: vec3<f32>,
    /// Where we are, in metres of the model: how far off, and how high above its foot.
    @location(6) @interpolate(flat) eye: vec2<f32>,
}

@vertex
fn vertex(packed: Vertex) -> Seen {
    var out: Seen;
    let v = decompress_vertex(packed, packed.instance_index);
    let world = mesh_functions::get_world_from_local(packed.instance_index);
    let foot = mesh_functions::mesh_position_local_to_world(world, vec4<f32>(v.position, 1.0)).xyz;
    let to = view.world_position - foot;
    let ahead = normalize(vec3<f32>(to.x, 0.0, to.z));
    let right = vec3<f32>(ahead.z, 0.0, -ahead.x);
    let size = v.normal.x;
    // Paint mirrors nothing but these: see surroundings.rs. No other camera's picture is that small.
    let small = view.viewport.z < 200.0;
    let drawn = select(picture_there(faraway(distance(weather.eye.xyz, foot), form.far.y)), 1.0, small);
    out.eye = vec2<f32>(max(length(to.xz), 1.0), to.y) / size;
    // What's nearer to us than the trunk looks larger, so there's room for it.
    let room = 1.0 + form.far.x / max(out.eye.x - form.far.x, form.far.x * 3.0);
    out.at = vec2<f32>((v.uv.x * 2.0 - 1.0) * form.far.x * room, (1.0 - v.uv.y) * form.crown.w * room);
    var p = foot + (right * out.at.x + vec3<f32>(0.0, out.at.y, 0.0)) * size;
    // As its leaves do on average.
    let sway = 0.45 * (1.0 - v.uv.y) * wind(foot);
    let lean = leant(foot, out.at.y * size);
    p += vec3<f32>(sway + lean.x, 0.0, sway * 0.5 + lean.y);
    if (drawn <= 0.0) { p = foot; }
    out.world = p;
    out.position = position_world_to_clip(p);
    out.foot = foot;
    out.how = vec3<f32>(size, fract(atan2(to.x, to.z) / TURN - v.normal.y) * SIDES, drawn);
    out.sun = vec3<f32>(v.uv_b, v.color.a);
    out.tint = tinted(v.color.r) * soaked();
    return out;
}

/// `deep`: how far it stands out of what's around it, in half widths; how open to the sky; wood.
struct Point { colour: vec4<f32>, deep: vec3<f32>, towards: f32 }

/// What's at `at` on the picture from `side`, when we stand `off` further round and at `eye`.
fn look(side: f32, off: f32, at: vec2<f32>, eye: vec2<f32>, lod: f32) -> Point {
    let c = cos(off);
    let s = sin(off);
    let half_ = form.far.x;
    let place = vec2<f32>(side % 4.0, floor(side / 4.0));
    var x = at.x / c;
    var y = at.y;
    var z = 0.0;
    var uv = vec2<f32>(0.0);
    var spot = vec2<f32>(0.0);
    // How deep it is there says where to look, and there it may be deeper or less. A blurred depth
    // (about 14 pixels to a side) moves branches as a whole; a sharp one tears them.
    let blurred = max(lod, log2(form.far.z / 8.0 / 14.0));
    for (var i = 0; i < 3; i++) {
        spot = vec2<f32>(x / half_ * 0.5 + 0.5, 1.0 - y / form.crown.w);
        uv = (place + clamp(spot, vec2<f32>(0.01, 0.004), vec2<f32>(0.99, 0.996))) * 0.25;
        if (i == 2) { break; }
        z = (textureSampleLevel(deep, photo_sampler, uv, blurred).r * 2.0 - 1.0) * half_;
        let nearer = 1.0 - (z * c + x * s) / eye.x;
        x = (at.x * nearer + z * s) / c;
        y = eye.y + (at.y - eye.y) * nearer;
    }
    var out: Point;
    // A little sharper than it should be: needles and gaps are worth some unrest.
    out.colour = textureSampleLevel(photo, photo_sampler, uv, max(lod - 0.6, 0.0));
    if (any(spot < vec2<f32>(0.0)) || any(spot > vec2<f32>(1.0))) { out.colour.a = 0.0; }
    out.deep = textureSampleLevel(deep, photo_sampler, uv, max(lod - 1.0, 0.0)).rgb;
    out.deep.r = out.deep.r * 2.0 - 1.0 - z / half_;
    out.towards = z * c + x * s;
    return out;
}

@fragment
fn fragment(in: Seen) -> Leaf {
    let step_ = max(length(dpdx(in.at)), length(dpdy(in.at)));
    let lod = max(log2(step_ / form.crown.w * form.far.w * 0.25), 0.0);
    let side = floor(in.how.y) % SIDES;
    let between = fract(in.how.y);
    // A setting with fewer branches shows one side at a time: `Has::branches`.
    let next = select(smoothstep(0.35, 0.65, between), step(0.5, between), weather.eye.w < 1.0);
    // Much of a picture is empty: where there's nothing even in a blurred one, that's all.
    let nearest = floor(in.how.y + 0.5) % SIDES;
    let rough = vec2<f32>(in.at.x / form.far.x * 0.5 + 0.5, 1.0 - in.at.y / form.crown.w);
    let tile = vec2<f32>(nearest % 4.0, floor(nearest / 4.0)) + clamp(rough, vec2<f32>(0.02), vec2<f32>(0.98));
    if (textureSampleLevel(photo, photo_sampler, tile * 0.25, max(lod, log2(form.far.z / 4.0 / 14.0))).a < 0.01) { discard; }
    var it: Point;
    if (next < 1.0) { it = look(side, between * TURN / SIDES, in.at, in.eye, lod); }
    if (next > 0.0) {
        let other = look((side + 1.0) % SIDES, (between - 1.0) * TURN / SIDES, in.at, in.eye, lod);
        if (next < 1.0) {
            // By how much of each is there, or the colour next to a leaf would come through.
            let share = next * other.colour.a / max(mix(it.colour.a, other.colour.a, next), 0.001);
            it.colour = vec4<f32>(mix(it.colour.rgb, other.colour.rgb, share), mix(it.colour.a, other.colour.a, next));
            it.deep = mix(it.deep, other.deep, share);
            it.towards = mix(it.towards, other.towards, share);
        } else {
            it = other;
        }
    }
    // An edge is as wide as a pixel, never more: some cards draw what's half there as a net of dots.
    let sharp = clamp(1.0 / max(fwidth(it.colour.a), 0.001), 3.0, 40.0);
    let alpha = partly(leafy(it.colour.a, 0.5, sharp, lod, 1.15), in.how.z, in.position.xy);
    let covers = samples(alpha, in.position.xy, fract(dot(in.foot.xz, vec2<f32>(0.37, 0.73))));
    if (alpha < 0.02 || covers == 0u) { discard; }

    let size = in.how.x;
    let to = view.world_position - in.foot;
    let ahead = normalize(vec3<f32>(to.x, 0.0, to.z));
    let right = vec3<f32>(ahead.z, 0.0, -ahead.x);
    // From the crown's middle to this leaf, in half widths and half heights.
    let q = (right * in.at.x + ahead * it.towards + vec3<f32>(0.0, in.at.y - form.crown.x, 0.0)) / form.crown.yzy;
    let wood = it.deep.b;
    let n = normalize(mix(q / max(length(q), 0.001) * 0.8 + vec3<f32>(0.0, 0.35, 0.0), ahead, wood) + vec3<f32>(0.0, 0.0001, 0.0));
    let V = normalize(view.world_position - in.world);
    let light = lit(in.world, n, V, it.deep.g, form.leaf.x, wood);
    let high = in.at.y / form.crown.w;
    let sun = in.sun.z * mix(in.sun.x, in.sun.y, smoothstep(0.1, 0.9, high)) * through_crown(q, form.crown.yz * size);
    // One bough hangs before the next: the front one has the light, and between them it's dark. On average
    // it stays as it was.
    let stands = (clamp(it.deep.r * RELIEF, -1.0, 1.0) - 0.12) * (1.0 - wood);
    let c = in.tint * it.colour.rgb * (light.sun * sun * (1.0 + 0.75 * stands) + light.sky * (1.0 + 0.45 * stands));
    return Leaf(vec4<f32>(exposed(hazed(c, in.world)), alpha), covers);
}
