// Cars, as Bevy draws them, but bent, and yours with the dirt it has gathered.
import bevy_pbr::render::{
    mesh_functions,
    forward_io::{Vertex, VertexOutput, FragmentOutput, decompress_vertex},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
    pbr_bindings::material,
    pbr_types::STANDARD_MATERIAL_FLAGS_UNLIT_BIT,
    view_transformations::position_world_to_clip,
};
import bevy_pbr::render::mesh_view_bindings::view;
import long_detour::look::bent::{bend, bent, CARBON};
import long_detour::look::around::{blots, skyline, smoother};
import long_detour::look::beads::{beads, gathered};
import long_detour::look::surroundings::{is_seen, seen};
import long_detour::look::torn::{Torn, torn, torn_plainly};
import long_detour::look::tail_lamp::{behind_glass, behind_tall_glass};
import long_detour::look::stuff::{stuff, flakes, weave, grain, creases, pile, brushed};

struct Car {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    // Inside what's covered of the pixel. At the pixel's middle, a narrow lip that only touches it would
    // have a normal from beyond its edge, and draw a row of dots.
    @location(1) @interpolate(perspective, centroid) world_normal: vec3<f32>,
    @location(2) color: vec4<f32>,
    /// Where on the car, metres, before it was bent; 1 on yours.
    @location(3) on: vec4<f32>,
    @location(4) @interpolate(flat) instance: u32,
    // Painted by an artist: see car_body/model.rs.
@if(VERTEX_UVS_A)
    @location(5) uv: vec2<f32>,
@if(VERTEX_TANGENTS)
    @location(6) tangent: vec4<f32>,
    /// How much more light from all round there is: see `from_the_seat`.
    @location(7) more: f32,
    /// How much a crash has squeezed the metal here: see torn.wesl.
    @location(8) strain: f32,
}

/// How far out a thin part is pushed along its normals, metres: trim of chrome and the joint round a
/// panel would be thinner than a pixel from some metres away, and break into dots. Never by so much
/// that one could see it grow.
fn thicker(at: vec3<f32>, kind: u32) -> f32 {
    let joint = kind == 7u;
    if (!joint && (material.metallic < 0.9 || material.clearcoat > 0.5)) { return 0.0; }
    let thin = joint || kind == 8u;
    let pixel = 2.0 * distance(at, view.world_position) / (view.clip_from_view[1][1] * view.main_pass_viewport.w);
    return min(pixel * select(0.35, 0.5, thin), select(0.0025, 0.004, thin));
}

@vertex
fn vertex(packed: Vertex) -> Car {
    var out: Car;
    let i = packed.instance_index;
    let v = decompress_vertex(packed, i);
    let metal = bend(i, v.position, v.normal, v.color);
    let world = mesh_functions::get_world_from_local(i);
    out.world_position = mesh_functions::mesh_position_local_to_world(world, vec4<f32>(metal.position, 1.0));
    out.world_normal = mesh_functions::mesh_normal_local_to_world(metal.normal, i);
    let more = thicker(out.world_position.xyz, stuff(v.color.a).kind);
    out.world_position += vec4<f32>(normalize(out.world_normal) * more, 0.0);
    out.position = position_world_to_clip(out.world_position.xyz);
    out.color = metal.colour;
    out.instance = i;
    out.strain = metal.strain;
@if(VERTEX_UVS_A)
    out.uv = v.uv;
@if(VERTEX_TANGENTS)
    out.tangent = mesh_functions::mesh_tangent_local_to_world(world, v.tangent, i);
    // Bumpers are made round their own middle.
    let tag = mesh_functions::get_tag(i);
    let part = (tag >> 8u) & 255u;
    var at = v.position;
    if (part == 1u) { at += vec3<f32>(0.0, bent.low.w, bent.low.z); }
    if (part == 2u) { at += vec3<f32>(0.0, bent.high.w, bent.high.z); }
    out.on = vec4<f32>(at, select(0.0, 1.0, (tag & 255u) == 1u));
    out.more = 1.0;
    if (out.on.w > 0.5) { out.more = from_the_seat(at, i); }
    return out;
}

/// How much dust and how much mud is here, 0 to 1. The wheels throw it up behind them, and most of
/// it stays low.
fn soiled(at: vec3<f32>) -> vec2<f32> {
    const WHEELS: f32 = 1.275;
    let behind = at.z + vec2<f32>(WHEELS, -WHEELS);
    // From just before a wheel to a metre behind it.
    let plumes = smoothstep(vec2<f32>(-0.45), vec2<f32>(0.15), behind) * (1.0 - smoothstep(vec2<f32>(0.3), vec2<f32>(1.2), behind));
    let plume = max(plumes.x, plumes.y);
    let tail = smoothstep(1.7, 2.1, at.z);
    let low = 1.0 - smoothstep(0.25, 1.05, at.y);
    let rough = blots(at * 5.0) * 0.6 + blots(at * 19.0) * 0.4;
    let dust = bent.dirt.x * (0.13 + 0.42 * low + 0.30 * plume * low + 0.30 * tail) * (0.45 + 1.1 * rough);
    let reach = bent.dirt.y * (0.10 + low * low * (0.55 + 0.75 * plume) + 0.2 * tail * low);
    let spots = blots(at * 34.0) * 0.55 + rough * 0.45;
    return clamp(vec2<f32>(dust, smoothstep(0.98, 0.80, spots + 0.75 - reach * 0.85)), vec2<f32>(0.0), vec2<f32>(0.95, 0.97));
}

/// How light a tyre is here, round its own middle: grooves where it rolls, and rings on its side.
fn tread(at: vec3<f32>, pixel: f32) -> f32 {
    let out = length(at.yz);
    // Anything else of rubber is further from the middle of what it belongs to.
    if (out > 0.40 || out < 0.17 || abs(at.x) > 0.16) { return 1.0; }
    let sharp = 1.0 - smoothstep(0.004, 0.014, pixel);
    let side = abs(at.x);
    let round = atan2(at.y, at.z) * 11.4592;
    // Three grooves all the way round, and short ones across its shoulders.
    let along = 1.0 - smoothstep(0.0028, 0.0045, abs(abs(side - 0.028) - 0.028));
    let across = smoothstep(0.066, 0.072, side) * (1.0 - smoothstep(0.10, 0.25, abs(fract(round) - 0.5)));
    let rolls = smoothstep(0.276, 0.284, out);
    let rings = 1.0 - smoothstep(0.002, 0.004, abs(abs(out - 0.245) - 0.012));
    let worn = mix(1.0 + 0.9 * rings, 1.35 - 1.2 * max(along, across * 0.8), rolls);
    return mix(1.0, worn, sharp);
}

/// How much more of the light from all round there is, seen from in here. The cabin's shade is made to be
/// looked at from outside, past the glass; whoever sits in it has eyes that are used to it.
fn from_the_seat(at: vec3<f32>, i: u32) -> f32 {
    let world = mesh_functions::get_world_from_local(i);
    let eye = (view.world_position - world[3].xyz) * mat3x3<f32>(world[0].xyz, world[1].xyz, world[2].xyz);
    let sits = all(abs(eye - vec3<f32>(0.0, 0.95, 0.1)) < vec3<f32>(0.6, 0.25, 0.5));
    // Not the bonnet: that's out in the light.
    return mix(1.0, select(1.0, 8.0, sits), smoothstep(-0.74, -0.62, at.z));
}

fn odd(v: vec3<f32>) -> bool {
    let b = bitcast<vec3<u32>>(v) & vec3<u32>(0x7f800000u);
    return b.x == 0x7f800000u || b.y == 0x7f800000u || b.z == 0x7f800000u;
}

@fragment
fn fragment(drawn: Car, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var in = drawn;
    // One pixel without a direction has light that's no number, and makes the whole picture black.
    if (!(dot(in.world_normal, in.world_normal) > 1e-6)) { in.world_normal = vec3<f32>(0.0, 1.0, 0.0); }
    var v: VertexOutput;
    v.position = in.position;
    v.world_position = in.world_position;
    v.world_normal = in.world_normal;
    v.color = in.color;
@if(VERTEX_UVS_A)
    v.uv = in.uv;
@if(VERTEX_TANGENTS)
    v.world_tangent = in.tangent;
@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    v.instance_index = in.instance;
    var pbr = pbr_input_from_standard_material(v, is_front);
    pbr.material.base_color = alpha_discard(pbr.material.flags, pbr.material.alpha_cutoff, pbr.material.base_color);
    let made = stuff(in.color.a);
    let pixel = max(length(dpdx(in.on.xyz)), length(dpdy(in.on.xyz)));
    let facing = max(dot(pbr.N, pbr.V), 0.0);
    let turns = vec2<f32>(length(dpdx(in.world_normal)), length(dpdy(in.world_normal)));
    // How what it mirrors turns from one pixel to the next, in the direction in which that is most.
    let smooth_r = reflect(-pbr.V, normalize(in.world_normal));
    let across = dpdx(smooth_r);
    let down = dpdy(smooth_r);
    let over = select(down, across, dot(across, across) > dot(down, down));
    var flaky = pbr.material.clearcoat > 0.5 && pbr.material.metallic > 0.0;
    var least = 0.5;
@if(VERTEX_UVS_A) {
    // Its maker painted it: no flakes, and where the paint is worn to rust or wood, no clear coat.
    flaky = false;
    least = 0.01;
    pbr.material.clearcoat *= 1.0 - smoothstep(0.50, 0.68, pbr.material.perceptual_roughness);
}
    if (flaky) {
        // The flakes lie under the clear coat, which stays smooth. Seen from the side there's more
        // pigment than metal in the way, so the colour is deeper.
        pbr.N = normalize(pbr.N + flakes(in.on.xyz, pixel));
        // What faces the road gets little light from the sky.
        let low = mix(0.55, 1.0, smoothstep(-0.5, 0.35, normalize(in.world_normal).y));
        pbr.diffuse_occlusion = min(pbr.diffuse_occlusion, vec3<f32>(low));
        pbr.material.base_color = vec4<f32>(pbr.material.base_color.rgb * mix(0.55, 1.15, facing), pbr.material.base_color.a);
    } else if (made.kind == 1u) {
        // Wet rubber is nearly black, and shines a little.
        let soaked = bent.glass.y * in.on.w;
        // A tyre stands over the road and in its arch: it has little of the sky's shine.
        pbr.specular_occlusion = 0.35;
        pbr.material.perceptual_roughness = mix(0.72, 0.45, soaked);
        pbr.material.reflectance = vec3<f32>(0.32);
        pbr.material.base_color = vec4<f32>(pbr.material.base_color.rgb * tread(in.on.xyz, pixel) * mix(0.8, 0.4, soaked), pbr.material.base_color.a);
    } else if (made.kind == 2u) {
        let thread = weave(in.on.xyz, in.world_normal, pixel);
        pbr.N = normalize(pbr.N + thread.xyz);
        // Loose fibres catch the light round the edge.
        let fuzz = 1.0 + 1.6 * pow(1.0 - facing, 3.0);
        pbr.material.base_color = vec4<f32>(pbr.material.base_color.rgb * (1.15 - 0.6 * thread.w) * fuzz, pbr.material.base_color.a);
        pbr.material.perceptual_roughness = 1.0;
        pbr.material.reflectance = vec3<f32>(0.08);
    } else if (made.kind == 3u) {
        pbr.N = normalize(pbr.N + grain(in.on.xyz, pixel));
        pbr.material.perceptual_roughness = 0.82;
        pbr.material.reflectance = vec3<f32>(0.20);
    } else if (made.kind == 4u) {
        let skin = creases(in.on.xyz, in.world_normal, pixel);
        pbr.N = normalize(pbr.N + skin.xyz);
        pbr.material.base_color = vec4<f32>(pbr.material.base_color.rgb * (1.08 - 0.4 * skin.w), pbr.material.base_color.a);
        // Where it's stretched it has worn a little smoother.
        pbr.material.perceptual_roughness = mix(0.64, 0.80, blots(in.on.xyz * 9.0));
        pbr.material.reflectance = vec3<f32>(0.25);
    } else if (made.kind == 5u) {
        let tuft = pile(in.on.xyz, in.world_normal, pixel);
        pbr.N = normalize(pbr.N + tuft.xyz);
        pbr.material.base_color = vec4<f32>(pbr.material.base_color.rgb * (1.3 - 0.9 * tuft.w), pbr.material.base_color.a);
        pbr.material.perceptual_roughness = 1.0;
        pbr.material.reflectance = vec3<f32>(0.03);
    } else if (made.kind == 6u) {
        pbr.N = normalize(pbr.N + brushed(in.on.xyz, pixel));
        pbr.material.metallic = 1.0;
        pbr.material.perceptual_roughness = 0.48;
    } else if (made.kind == 7u) {
        // No light comes back out of it.
        pbr.material.perceptual_roughness = 1.0;
        pbr.material.reflectance = vec3<f32>(0.0);
    } else if (made.kind == 8u) {
        // All its edges fall into one pixel: that shows their light evened out, not one glint of it.
        pbr.material.perceptual_roughness = mix(pbr.material.perceptual_roughness, 0.5, smoothstep(0.0008, 0.004, pixel));
    }
    // Once its nose has broken, a race car shows black carbon under its paint, not steel.
    let steel = select(1.0, 0.0, in.strain > 0.5 * CARBON);
    let strain = in.strain - CARBON * (1.0 - steel);
    if (strain > 0.02 && (pbr.material.clearcoat > 0.5 || pbr.material.metallic > 0.9)) {
        let world = mesh_functions::get_world_from_local(in.instance);
        // `Low` has nothing to mirror, and that's how it's known here.
        var metal: Torn;
        if (is_seen()) {
            metal = torn(in.on.xyz, min(strain, 1.0), pixel);
        } else {
            metal = torn_plainly(in.on.xyz, min(strain, 1.0), pixel);
        }
        let leans = mat3x3<f32>(world[0].xyz, world[1].xyz, world[2].xyz) * metal.tilt;
        pbr.N = normalize(pbr.N + leans);
        // Only paint comes off.
        let painted = step(0.5, pbr.material.clearcoat);
@if(STANDARD_MATERIAL_CLEARCOAT)
        pbr.clearcoat_N = normalize(pbr.clearcoat_N + leans);
        // Carbon has no primer to show, and its paint only goes along the breaks.
        let dull = max(metal.bare, metal.primer * steel) * painted;
        let under = mix(vec3<f32>(0.02), mix(vec3<f32>(0.24, 0.23, 0.22), vec3<f32>(0.50, 0.49, 0.47), metal.bare), steel);
        pbr.material.base_color = vec4<f32>(mix(pbr.material.base_color.rgb, under, dull), pbr.material.base_color.a);
        pbr.material.metallic = mix(pbr.material.metallic, 0.75 * metal.bare * steel, dull);
        pbr.material.perceptual_roughness = mix(pbr.material.perceptual_roughness, mix(0.78, 0.55, metal.bare), dull);
        pbr.material.clearcoat *= 1.0 - dull;
        // No light comes back out of a split. Carbon breaks off instead.
        let shut = 1.0 - metal.open * painted * steel;
        pbr.material.base_color = vec4<f32>(pbr.material.base_color.rgb * mix(0.02, 1.0, shut), pbr.material.base_color.a);
        pbr.material.metallic *= shut;
        pbr.material.clearcoat *= shut;
        pbr.material.perceptual_roughness = mix(1.0, pbr.material.perceptual_roughness, shut);
        pbr.material.reflectance *= shut;
    }
    if (strain > 1.1) {
        // Where a piece has broken off: the torn edge of the carbon, and behind it the dark.
        let fibre = 1.0 - smoothstep(1.1, 1.6, strain);
        // Behind a steel wing it's sheet with a thin coat of the car's paint, and the road's dirt.
        let coat = 0.5 * pbr.material.base_color.rgb + vec3<f32>(0.115, 0.110, 0.102);
        let sheet = coat * (0.55 + 0.9 * blots(in.on.xyz * 7.0));
        pbr.material.base_color = vec4<f32>(mix(vec3<f32>(0.012), sheet, steel) + 0.05 * fibre, 1.0);
        pbr.material.emissive = vec4<f32>(0.0);
        pbr.material.perceptual_roughness = 0.9;
        pbr.material.metallic = 0.0;
        pbr.material.clearcoat = 0.0;
        pbr.specular_occlusion = mix(0.2, 0.8, steel);
    }
    pbr.diffuse_occlusion *= in.more;
    let glow = pbr.material.emissive.rgb;
    if (in.on.w > 0.5 && glow.r > 20.0 * max(glow.g, glow.b)) {
        // Only tail lamps are so red.
        var glass = behind_glass(in.on.xyz, pixel);
@if(VERTEX_UVS_A)
        glass = behind_tall_glass(in.on.xyz, pixel);
        let right = normalize(mesh_functions::get_world_from_local(in.instance)[0].xyz);
        pbr.material.emissive = vec4<f32>(glow * glass.x, pbr.material.emissive.a);
        pbr.N = normalize(pbr.N + right * glass.y);
        pbr.material.perceptual_roughness = 0.12;
    }
    // Paint has a clear coat, and chrome is all metal. Nothing sticks to the seats.
    if (in.on.w > 0.5 && bent.dirt.x + bent.dirt.y > 0.0 && (pbr.material.clearcoat > 0.5 || pbr.material.metallic > 0.9)) {
        let dirt = soiled(in.on.xyz);
        let most = max(dirt.x, dirt.y);
        let colour = mix(vec3<f32>(0.34, 0.255, 0.165), vec3<f32>(0.075, 0.050, 0.030), dirt.y);
        pbr.material.base_color = vec4<f32>(mix(pbr.material.base_color.rgb, colour, most), pbr.material.base_color.a);
        pbr.material.perceptual_roughness = mix(pbr.material.perceptual_roughness, 0.92, most);
        pbr.material.metallic *= 1.0 - most;
        pbr.material.clearcoat *= 1.0 - most;
    }
    let chrome = pbr.material.metallic > 0.9 && pbr.material.clearcoat < 0.5;
    // From further away even the largest bead is smaller than a pixel.
    var near = (1.0 - smoothstep(0.005, 0.010, pixel)) * step(0.5, in.on.w) * step(0.03, bent.glass.y);
@if(VERTEX_UVS_A) {
    // The lining of its cabin is painted too, and it doesn't rain in there.
    let from_middle = in.on.xyz - vec3<f32>(0.0, 0.85, -0.15);
    let way = vec3<f32>(dot(in.world_normal, mesh_functions::get_world_from_local(in.instance)[0].xyz),
        dot(in.world_normal, mesh_functions::get_world_from_local(in.instance)[1].xyz),
        dot(in.world_normal, mesh_functions::get_world_from_local(in.instance)[2].xyz));
    if (!is_front || (all(abs(from_middle) < vec3<f32>(0.66, 0.42, 0.85)) && dot(from_middle, way) < 0.0)) { near = 0.0; }
}
    var glint = vec3<f32>(0.0);
@if(STANDARD_MATERIAL_CLEARCOAT) {
    if (near > 0.0) {
        let world = mesh_functions::get_world_from_local(in.instance);
        let axes = mat3x3<f32>(world[0].xyz, world[1].xyz, world[2].xyz);
        let water = beads(in.on.xyz, normalize(in.world_normal) * axes, pixel);
        let there = water.w * near;
        // And it's a lens: one spot at its rim gathers the sky. On dark paint that's all one sees of a drop.
        let brim = dot(water.xyz, normalize(vec3<f32>(0.25, 1.0, -0.35)));
        glint = gathered() * there * smoothstep(0.22, 0.55, brim);
        pbr.clearcoat_N = normalize(pbr.clearcoat_N + axes * water.xyz * there);
        // The far side of a drop is where the light comes out.
        let lit = dot(water.xyz, vec3<f32>(0.0, -1.0, 0.0)) * 0.5;
        pbr.material.base_color = vec4<f32>(pbr.material.base_color.rgb * mix(1.0, 0.8 + lit, there), pbr.material.base_color.a);
    }
}
    pbr.material.perceptual_roughness = smoother(pbr.material.perceptual_roughness, turns, select(0.3, 0.03, chrome));
    pbr.material.clearcoat_perceptual_roughness = smoother(pbr.material.clearcoat_perceptual_roughness, turns, 0.3);
    var mirrors = vec3<f32>(0.0);
    if (pbr.material.clearcoat > least || pbr.material.metallic > 0.5) {
        var facing_out = normalize(in.world_normal);
@if(STANDARD_MATERIAL_CLEARCOAT)
        facing_out = pbr.clearcoat_N;
        let r = reflect(-pbr.V, facing_out);
        if (in.on.w > 0.5 && is_seen()) {
            let there = seen(r, over);
            pbr.specular_occlusion = 1.0 - there.a;
            // The clear coat mirrors like glass. Below it the flakes do, in their own colour.
            let coat = pbr.material.clearcoat * (0.04 + 0.96 * pow(1.0 - max(dot(facing_out, pbr.V), 0.0), 5.0));
            let metal = pbr.material.metallic * (1.0 - coat) * (1.0 - 0.5 * pbr.material.perceptual_roughness);
            mirrors = there.rgb * (coat + metal * pbr.material.base_color.rgb);
        } else {
            pbr.specular_occlusion = skyline(in.world_position.xyz, r, select(0.0, 1.0, chrome));
        }
    }
    var out: FragmentOutput;
    if ((pbr.material.flags & STANDARD_MATERIAL_FLAGS_UNLIT_BIT) == 0u) {
        out.color = apply_pbr_lighting(pbr);
        out.color = vec4<f32>(out.color.rgb + mirrors + glint, out.color.a);
        if (max(glow.r, glow.g) == 0.0) {
            // The card averages a pixel's four samples before the light is brought down to what a
            // screen can show. So one dazzling sample would take the whole pixel, and edges got steps.
            // Trim and small parts stand right beside the headlamps: they stay below white.
            let small = made.kind == 8u || (pbr.material.metallic < 0.9 && pbr.material.clearcoat < 0.5);
            let bright = max(out.color.r, max(out.color.g, out.color.b));
            if (bright > 1.0) {
                let most = select(1.0 + 2.0 * (1.0 - exp((1.0 - bright) * 0.5)), 1.0, small);
                out.color = vec4<f32>(out.color.rgb * most / bright, out.color.a);
            }
        }
    } else {
        out.color = pbr.material.base_color;
    }
    // Hardly any light gets into the gaps between the panels.
    out.color = vec4<f32>(out.color.rgb * made.open, out.color.a);
    out.color = main_pass_post_lighting_processing(pbr, out.color);
    if (max(out.color.r, max(out.color.g, out.color.b)) > 2000.0) {
        out.color = vec4<f32>(3.0, 3.0, 0.0, 1.0);
    }
    if (odd(out.color.rgb)) {
        var c = vec3<f32>(1.0, 1.0, 1.0);
        if (odd(mirrors + glint)) { c = vec3<f32>(1.0, 0.5, 0.0); }
        if (odd(pbr.material.base_color.rgb)) { c = vec3<f32>(0.0, 0.0, 1.0); }
        if (odd(pbr.N)) { c = vec3<f32>(0.0, 1.0, 0.0); }
        if (odd(drawn.world_normal)) { c = vec3<f32>(1.0, 0.0, 0.0); }
        out.color = vec4<f32>(c * 3.0, 1.0);
    }
    return out;
}
