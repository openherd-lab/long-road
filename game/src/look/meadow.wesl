// What lies between the tufts of a meadow: last year's stalks, flat and matted, and short green growing through.
import long_detour::look::skins::{Skin, skin, raised, noise, GRASS, LITTER};

/// `land`: the withered grass, as it was photographed from above. From there it's one even tan, and with a low sun on
/// it that's sand. So its stalks get what one sees standing in it: dark gaps, pale tops. `bare`: how much of it
/// is the meadow's, 0 in a wood. `dist`: metres from the eye, and from `FAR` on tufts hide the ground.
fn matted(land: Skin, p: vec2<f32>, px: vec2<f32>, py: vec2<f32>, medium: f32, small: f32, dist: f32, bare: f32) -> Skin {
    var k = land;
    let near = bare * smoothstep(FAR, FAR * 0.5, dist);
    if (near <= 0.0) { return k; }
    // The same again, turned and half as large: seen from a metre and a half its stalks are as thick as real ones.
    let turned = skin(GRASS, vec2<f32>(p.x * 0.8 - p.y * 0.6, p.x * 0.6 + p.y * 0.8) + 1.3, vec2<f32>(px.x * 0.8 - px.y * 0.6, px.x * 0.6 + px.y * 0.8), vec2<f32>(py.x * 0.8 - py.y * 0.6, py.x * 0.6 + py.y * 0.8), 0.85);
    let stalks = clamp((land.h + turned.h - 0.82) * 4.5, -0.8, 1.3);
    k.c = mix(k.c, (k.c * 0.5 + turned.c * 0.4) * vec3<f32>(0.78, 0.84, 0.88) * (1.0 + stalks), near);
    k.n = mix(k.n, (k.n + turned.n) * 0.9, near);
    // Moss and short blades, in the hollows first.
    let grown = near * smoothstep(0.30, 0.55, noise(p * 1.9 + 23.0) * 0.5 + small * 0.25 + medium * 0.25);
    var short = skin(LITTER, p + 0.7, px, py, 0.55);
    short.c *= vec3<f32>(1.15, 1.10, 0.80) * (0.4 + 1.6 * short.h);
    let t = raised(grown, land.h, short.h) * 0.8;
    return Skin(mix(k.c, short.c, t), mix(k.h, short.h, t), mix(k.n, short.n, t), mix(k.r, short.r, t));
}

const FAR = 40.0;
