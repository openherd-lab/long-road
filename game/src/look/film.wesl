// How the finished picture is developed, as a film is: contrast and colour. The step to the screen's own
// colours comes later, from the engine, and is a soft curve of its own: 1 % of light is already a tenth
// of the way to white there. So whatever lifts the shade here takes the black out of the picture.

import long_detour::look::sums::power;

/// `film`: how much the shade is lifted, contrast, how bright its middle grey becomes, and the
/// sharpness, which isn't for here. `night`: how dark it is outside. `dull`: how grey the day is.
fn developed(before: vec3<f32>, film: vec4<f32>, night: f32, dull: f32) -> vec3<f32> {
    // Dark a little darker, bright brighter, round a middle grey; by night less, or nothing would be
    // left. Measured against what it should look like: most of it is neither black nor white.
    let light = max(dot(before, vec3<f32>(0.2126, 0.7152, 0.0722)), 0.0001);
    let dark = smoothstep(0.3, 0.8, night);
    let strong = mix(film.y, 1.08, dark);
    let lift = mix(film.x, 0.85, dark);
    let wanted = 0.20 * power(light / 0.20, strong) * mix(film.z, 1.34, dark)
        // In the evening what's in the shade can still be read: a car's gaps, its wheels.
        * (1.0 + lift * (1.0 - smoothstep(0.0, 0.14, light)));
    let c = mix(vec3<f32>(light), before, 1.06) * (wanted / light);
    // Shadows are the sky's, a little blue; what's bright is a little warm.
    let bright = smoothstep(0.05, 1.2, light);
    let toned = c * mix(vec3<f32>(0.90, 0.98, 1.10), vec3<f32>(1.05, 1.0, 0.94), bright);
    return mix(toned, rainy(toned), dull);
}

/// On a grey day black is a deep blue, as ink is, and what's neither dark nor bright is nearly grey.
/// Measured step by step, from black to white, against how another game's rain looks.
fn rainy(c: vec3<f32>) -> vec3<f32> {
    let light = dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
    let deep = 1.0 - smoothstep(0.002, 0.035, light);
    let middle = smoothstep(0.13, 0.26, light) * (1.0 - smoothstep(0.45, 0.95, light));
    let inked = c * mix(vec3<f32>(1.0), vec3<f32>(0.55, 1.02, 1.12), deep)
        // Nothing at all stays black.
        + vec3<f32>(0.0, 0.0, 0.003) * deep * min(light / 0.002, 1.0);
    return inked * mix(vec3<f32>(1.0), vec3<f32>(1.035, 1.0, 0.93), middle);
}
