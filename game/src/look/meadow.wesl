// What lies between the tufts of a meadow: last year's stalks, flat and matted, and short green growing through.
import long_detour::look::light::wet;
import long_detour::look::skins::{colours, colours_sampler, Skin, raised, GRASS, LITTER};

/// `land`: the withered grass, as it was photographed from above. From there it's one even tan, and with a low sun on
/// it that's sand. So its stalks get what one sees standing in it: dark gaps, pale tops. `bare`: how much of it
/// is the meadow's, 0 in a wood. `dist`: metres from the eye, and from `FAR` on tufts hide the ground.
fn matted(land: Skin, p: vec2<f32>, px: vec2<f32>, py: vec2<f32>, medium: f32, small: f32, dist: f32, bare: f32) -> Skin {
    var k = land;
    let near = bare * smoothstep(FAR, FAR * 0.5, dist);
    if (near <= 0.0) { return k; }
    let grown = near * smoothstep(0.34, 0.60, small * 0.6 + medium * 0.4);
    @if(!FOUR_SAMPLES) {
        // On `low` nothing more is read: the one photograph, with the gaps and the green painted over it.
        let stalks = clamp((land.h - 0.41) * 5.0, -0.75, 1.0);
        k.c *= mix(vec3<f32>(1.0), vec3<f32>(0.80, 0.86, 0.90) * (1.0 + stalks), near);
        k.c *= mix(vec3<f32>(1.0), vec3<f32>(0.62, 0.80, 0.50), grown * 0.8);
        return k;
    }
    @if(FOUR_SAMPLES) {
        // The same again, turned and half as large: seen from a metre and a half its stalks are as thick as real
        // ones. Only its colours and how high it stands: the bumps of the first are enough.
        let turn = mat2x2<f32>(0.8, 0.6, -0.6, 0.8) * 0.85;
        let turned = textureSampleGrad(colours, colours_sampler, turn * p + 1.3, GRASS, turn * px, turn * py);
        let stalks = clamp((land.h + turned.a - 0.82) * 4.5, -0.8, 1.3);
        k.c = mix(k.c, (k.c * 0.5 + turned.rgb * 0.4) * vec3<f32>(0.78, 0.84, 0.88) * (1.0 + stalks), near);
        if (grown <= 0.0) { return k; }
        // Moss and short blades, in the hollows first.
        let short = textureSampleGrad(colours, colours_sampler, p * 0.55 + 0.7, LITTER, px * 0.55, py * 0.55);
        let t = raised(grown, land.h, short.a) * 0.8;
        k.c = mix(k.c, short.rgb * vec3<f32>(1.15, 1.10, 0.80) * (0.4 + 1.6 * short.a), t);
        k.h = mix(k.h, short.a, t);
        return k;
    }
}

const FAR = 26.0;

/// How dry the meadow is there, 0 to 1: as `meadow` in plants/mow.rs, so that the ground goes with its tufts.
fn withered(p: vec2<f32>) -> f32 {
    let wide = sin(p.x * 0.31 + sin(p.y * 0.17) * 1.9) * sin(p.y * 0.23 + sin(p.x * 0.13) * 2.3);
    let small = sin(p.x * 1.13 + sin(p.y * 0.71) * 1.4) * sin(p.y * 0.97 + cos(p.x * 0.83) * 1.7);
    return clamp(0.66 + 0.50 * wide + 0.28 * small, 0.0, 1.0);
}

/// Far off one sees no ground between the blades, only grass: its colours, in the light and dark of `land`.
/// `thick`: how much of it grows there, less in a wood. `tufts`: their shade and streaks, 0 to 1.
fn overgrown(c: vec3<f32>, p: vec2<f32>, dist: f32, side: f32, thick: f32, tufts: f32) -> vec3<f32> {
    let t = thick * max(smoothstep(14.0, 34.0, dist), smoothstep(20.0, 29.0, side)) * smoothstep(5.5, 9.0, side);
    if (t <= 0.0) { return c; }
    let grass = mix(vec3<f32>(0.088, 0.118, 0.034), vec3<f32>(0.215, 0.168, 0.070), withered(p) * 0.85) * mix(vec3<f32>(1.0), vec3<f32>(0.68, 0.95, 0.58), wet());
    let light = clamp(dot(c, vec3<f32>(0.3, 0.6, 0.1)) * 9.0, 0.5, 1.5);
    return mix(c, grass * (0.45 + 0.55 * light) * (0.45 + 1.1 * tufts), t);
}
