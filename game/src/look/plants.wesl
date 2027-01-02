// Trees, bushes and grass near the road. uv: into the photographs, or below 0 for wood, which has
// its own colour. colour: tint, and how open to the sky. uv_b: how far it sways; sun past the hills.
// Trees and bushes are otherwise (plants/thinning.rs): a leaf's colour is the way to the middle of its spray, and
// uv_b.y what becomes of it further off. Wood has its thickness in uv.y.
import bevy_pbr::render::{mesh_functions, forward_io::{Vertex, decompress_vertex}, mesh_view_bindings::view, view_transformations::position_world_to_clip};
import long_detour::look::{light::{SUN, exposed, sunshine, haze, weather}, crown::{Form, faraway, model_gone, partly, leafy, samples, Leaf, wind, rustle, gives_way, pressed, leant, tinted, soaked, through_crown, lit, facing}};
import long_detour::look::sums::{halfway, power};

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var photo: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var photo_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var<uniform> form: Form;
/// Which way a leaf looks (right, up), and how much light comes through it.
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var relief: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var bark: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(5) var bark_sampler: sampler;

/// Light and haze are worked out at the corners: these cover each other many times over, so each
/// pixel does only what it must.
struct Lit {
    @builtin(position) position: vec4<f32>,
    @location(0) world: vec4<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) sunlit: vec3<f32>,
    @location(3) sky: vec3<f32>,
    /// The air's own light, and how much of what's behind it comes through.
    @location(4) air: vec4<f32>,
    /// The sun it gets as worked out beforehand, how much that counts, and how much of the plant is
    /// drawn from its far picture.
    @location(5) shade: vec3<f32>,
    /// Which way the spray looks.
    @location(6) normal: vec3<f32>,
}

/// Where a corner of a tree `away` metres off is. At 27.5 and at 40 metres a simpler mesh takes over (near.rs),
/// with half the sprays, each larger. Just before, those that go shrink, and those that stay grow.
fn sized(p: vec3<f32>, n: vec3<f32>, colour: vec3<f32>, uv: vec2<f32>, fates: f32, away: f32) -> vec3<f32> {
    // Done a metre and a half before, as the meshes change a little sooner or later.
    let far = away / clamp(weather.eye.w, 0.7, 1.33);
    let t = clamp((vec2<f32>(far) - vec2<f32>(17.0, 29.0)) / vec2<f32>(9.0, 9.5), vec2<f32>(0.0), vec2<f32>(1.0));
    let step_ = vec2<f32>(fates % 4.0, floor(fates / 4.0));
    // By the square, for the crown to stay as full in between.
    let sizes = select(select(vec2<f32>(1.0), 1.0 + 0.3 * t, step_ == vec2<f32>(1.0)), 1.0 - t * t, step_ == vec2<f32>(2.0));
    let size = sizes.x * sizes.y;
    return p + select(colour, -n * max(uv.y, 0.0), uv.x < -0.5) * (1.0 - size);
}

@vertex
fn vertex(packed: Vertex) -> Lit {
    var out: Lit;
    let leaf = form.leaf;
    var v = decompress_vertex(packed, packed.instance_index);
    let world = mesh_functions::get_world_from_local(packed.instance_index);
    if (leaf.w < 0.5) {
        v.position = sized(v.position, v.normal, v.color.rgb, v.uv, v.uv_b.y, distance(weather.eye.xyz, world[3].xyz));
        if (v.uv.x > -0.5) { v.color = vec4<f32>(1.0, 1.0, 1.0, v.color.a); }
        v.uv_b.y = 1.0;
    }
    var p = mesh_functions::mesh_position_local_to_world(world, vec4<f32>(v.position, 1.0));
    let grass = leaf.w > 0.5;
    let to_eye = view.world_position - p.xyz;
    let dist = length(to_eye);
    let V = to_eye / dist;
    // A tuft goes down and thins out as one: if each corner did by itself, it would be cut from corner to corner.
    var wide = vec3<f32>(0.0);
    if (grass) {
        let turn = floor(v.normal.y) / 255.0 * 3.14159265;
        wide = vec3<f32>(cos(turn), 0.0, sin(turn)) * 0.60 * 4.0 * fract(v.normal.y);
    }
    let foot = p.xyz - wide * sign(fract(v.uv.x * 4.0) - 0.5);
    let off = distance(view.world_position, foot);
    let sway = v.uv_b.x * wind(p.xyz);
    p.x += sway;
    p.z += sway * 0.5;
    if (!grass && v.uv.x > -0.5) { p = vec4<f32>(p.xyz + rustle(p.xyz, p.xyz - world[3].xyz, v.uv_b.x, leaf.x), 1.0); }
    // Somebody ran into this one: the trunk bends more the higher up.
    let root = world[3].xyz;
    let lean = leant(root, p.y - root.y);
    p.x += lean.x;
    p.z += lean.y;
    if (grass) {
        p.y -= pressed(p.xyz, foot, wide);
    } else if (leaf.w > 0.1) {
        p = vec4<f32>(gives_way(p.xyz, world[3].xyz), 1.0);
    }

    // The tag: sun past the hills; a shade of its own; sun past the woods, at its foot and its top.
    let tag = mesh_functions::get_tag(packed.instance_index);
    let sun = v.uv_b.y * f32(tag & 255u) / 255.0;
    var tint = v.color.rgb * tinted(f32((tag >> 8u) & 255u) / 100.0);
    if (!grass) { tint *= soaked(); }
    let open = v.color.a;
    // Rain makes the grass green again.
    if (grass) { tint *= mix(vec3<f32>(1.0), vec3<f32>(0.76, 0.95, 0.60), weather.wet); }
    let wood = f32(v.uv.x < -0.5);
    // Grass has a number of its own in its normal: with distance, fewer and fewer stand.
    var up = v.normal;
    if (grass) { up = vec3<f32>(0.0, 1.0, 0.0); }
    let n = normalize(mesh_functions::mesh_normal_local_to_world(up, packed.instance_index) + vec3<f32>(0.0, 0.0001, 0.0));

    let light = lit(p.xyz, n, V, open, leaf.x, wood);
    let air = haze(p.xyz);
    out.sunlit = exposed(tint * light.sun * sun) * air.a;
    out.sky = exposed(tint * light.sky) * air.a;
    // Grass has in its normal how much sun gets past the woods, for where trees cast no shadow.
    out.shade = vec3<f32>(v.normal.z, smoothstep(16.0, 38.0, dist / weather.eye.w), 0.0);
    if (!grass) {
        // Well before its far picture takes over it's shaded as that is.
        let away = distance(weather.eye.xyz, root);
        let size = length(world[1].xyz);
        let q = mesh_functions::mesh_normal_local_to_world(v.position - vec3<f32>(0.0, form.crown.x, 0.0), packed.instance_index);
        let up = (p.y - root.y) / size;
        let arm = normalize(q) * length(v.position - vec3<f32>(0.0, form.crown.x, 0.0));
        let past = mix(f32((tag >> 16u) & 255u), f32(tag >> 24u), smoothstep(0.1, 0.9, up / form.crown.w)) / 255.0;
        let reach = form.far.y * weather.eye.w;
        out.shade = vec3<f32>(past * through_crown(arm / form.crown.yzy, form.crown.yz * size), smoothstep(0.35, 0.78, away / reach), model_gone(faraway(away, form.far.y)));
    }
    out.normal = n;
    out.air = vec4<f32>(exposed(air.rgb), air.a);
    out.world = p;
    out.uv = v.uv;
    out.position = position_world_to_clip(p.xyz);
    if (grass && v.normal.x < smoothstep(35.0, 105.0, off) * 0.72) { out.position = vec4<f32>(0.0, 0.0, -1.0, 1.0); }
    // Near us stand real blades instead (blades.wesl), where the setting has them: `crown.x`.
    if (grass && form.crown.x > 0.5 && v.normal.x > smoothstep(11.0, 26.0, off)) { out.position = vec4<f32>(0.0, 0.0, -1.0, 1.0); }
    return out;
}

/// The bark around a trunk or a branch: once round, and as high as that is wide on a grown tree.
/// `dx`, `dy`: how the normal and the height change to the next pixel.
fn barked(n: vec3<f32>, y: f32, dx: vec4<f32>, dy: vec4<f32>) -> vec3<f32> {
    let flat = max(dot(n.xz, n.xz), 0.02);
    // By hand, as the angle jumps once around.
    let gx = vec2<f32>((n.z * dx.x - n.x * dx.z) / flat / 6.2831853, dx.w / 1.3);
    let gy = vec2<f32>((n.z * dy.x - n.x * dy.z) / flat / 6.2831853, dy.w / 1.3);
    return textureSampleGrad(bark, bark_sampler, vec2<f32>(atan2(n.x, n.z) / 6.2831853, -y / 1.3), gx, gy).rgb * 4.0;
}

struct Needle { sun: vec3<f32>, sky: f32 }

/// What each leaf or needle makes of the light its spray gets: how much more or less of it, and a
/// gleam along the wet or waxy ones. `pw`, `pt`: how far the next pixel is in
/// the world and in the photograph, so which way the photograph lies.
fn needle(in: Lit, pw: mat2x3<f32>, pt: mat2x2<f32>, found: vec3<f32>) -> Needle {
    let n = normalize(in.normal);
    let V = normalize(view.world_position - in.world.xyz);
    let turned = sign(pt[0].x * pt[1].y - pt[1].x * pt[0].y);
    let right = (pw[0] * pt[1].y - pw[1] * pt[0].y) * turned;
    let down = (pw[1] * pt[0].x - pw[0] * pt[1].x) * turned;
    let slant = (found.xy * 2.0 - 1.0) * 1.3;
    let over = normalize(right + vec3<f32>(1e-7, 0.0, 0.0)) * slant.x - normalize(down + vec3<f32>(0.0, 1e-7, 0.0)) * slant.y;
    let m = normalize(n + over);
    let passes = form.leaf.x;
    var out: Needle;
    // Thick places keep the light, thin ones and the ends glow.
    out.sun = facing(m, V, passes * found.z * 1.7, 0.0) / max(facing(n, V, passes, 0.0), vec3<f32>(0.08));
    let gleam = power(max(dot(m, halfway(V, SUN)), 0.0), 18.0) * (0.5 + 1.2 * weather.wet);
    out.sun = min(out.sun + gleam, vec3<f32>(3.5));
    out.sky = (1.0 + 0.45 * (m.y - n.y)) * (0.62 + 0.62 * found.z);
    return out;
}

/// How much of a tuft is there `up` from its foot, 0 to 1, at `along` in its photograph. With one sample
/// a pixel nothing can fade, and a foot that does ends in a straight line above the ground: there
/// each strand comes out of the ground by itself, one a little higher than the next.
fn rooted(up: f32, along: f32) -> f32 {
    @if(FOUR_SAMPLES) { return smoothstep(0.0, 0.22, up) * 0.75 + 0.25; }
    @else {
        let strand = along * 210.0 + sin(along * 97.0) * 2.0;
        let own = fract(sin(floor(strand) * 12.9898) * 43758.547);
        let tooth = abs(fract(strand) * 2.0 - 1.0);
        return smoothstep(-0.02, 0.02, up - (0.1 + own * own) * tooth * 0.34);
    }
}

@fragment
fn fragment(in: Lit) -> Leaf {
    let leaf = form.leaf;
    let at = in.uv * leaf.yz;
    let wide = max(dot(dpdx(at), dpdx(at)), dot(dpdy(at), dpdy(at)));
    let photo_ = textureSample(photo, photo_sampler, in.uv);
    let found = textureSample(relief, photo_sampler, in.uv).xyz;
    let pw = mat2x3<f32>(dpdx(in.world.xyz), dpdy(in.world.xyz));
    let pt = mat2x2<f32>(dpdx(in.uv), dpdy(in.uv));
    let bx = vec4<f32>(dpdx(in.normal), pw[0].y);
    let by = vec4<f32>(dpdy(in.normal), pw[1].y);
    // By its shorter side: seen at a slant a photograph stays sharp across.
    let lod = 0.5 * log2(max(min(dot(dpdx(at), dpdx(at)), dot(dpdy(at), dpdy(at))), 1e-6));
    var base = vec3<f32>(1.0);
    var alpha = 1.0;
    // Small pictures lose their thin parts: make up for it, then sharpen the edge for coverage.
    // Outside the `if`: WebGPU only compares neighbouring pixels where all of them pass.
    var a = photo_.a;
    if (leaf.w > 0.5) { a *= 1.0 + max(0.5 * log2(max(wide, 1e-6)), 0.0) * 0.03; }
    // Grass comes out of the ground softly, not from a cut edge.
    if (leaf.w > 0.5) { a *= rooted((0.585 - in.uv.y) / 0.58, in.uv.x); }
    let edge = max(fwidth(a), 0.0001);
    if (in.uv.x > -0.5) {
        base = photo_.rgb;
        // Little light gets down between the strands. Where the foot fades, that's the ground's part.
        @if(!FOUR_SAMPLES) { if (leaf.w > 0.5) { base *= 0.45 + 0.55 * smoothstep(0.0, 0.5, (0.585 - in.uv.y) / 0.58); } }
        alpha = leafy(a, 0.42, 1.0 / edge, select(lod, 0.0, leaf.w > 0.5), 1.6);
    } else {
        base = barked(in.normal, in.world.y, bx, by);
    }
    alpha = partly(alpha, 1.0 - in.shade.z, in.position.xy);
    let covers = samples(alpha, in.position.xy, fract(dot(in.normal, vec3<f32>(3.7, 6.1, 2.3))));
    if (alpha < 0.02 || covers == 0u) { discard; }
    var sun = in.shade.x;
    if (in.shade.y < 1.0) { sun = mix(sunshine(in.world, vec3<f32>(0.0, 1.0, 0.0), in.position.xy, 1.0), sun, in.shade.y); }
    // At a triangle's edge a light can come out below zero, and that's a black dot.
    var each = Needle(vec3<f32>(1.0), 1.0);
    // Up to where the far pictures take over, which know nothing of it.
    if (in.uv.x > -0.5 && leaf.w < 0.5 && in.shade.y < 1.0) {
        each = needle(in, pw, pt, found);
        each.sun = mix(each.sun, vec3<f32>(1.0), in.shade.y);
        each.sky = mix(each.sky, 1.0, in.shade.y);
    }
    let light = max(in.sunlit, vec3<f32>(0.0)) * sun * each.sun + max(in.sky, vec3<f32>(0.0)) * each.sky;
    // A lamp lights the blades' ends; between their feet it's dark.
    var foot = 1.0;
    if (leaf.w > 0.5) { foot = mix(1.0, 0.22 + 0.78 * smoothstep(0.08, 0.62, (0.585 - in.uv.y) / 0.58), smoothstep(0.3, 0.6, weather.night)); }
    return Leaf(vec4<f32>(base * light * foot + in.air.rgb, alpha), covers);
}
