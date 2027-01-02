// Sheet metal up close, where a crash has squeezed it: it breaks into flat pieces with sharp folds
// between them, the paint cracks along the folds, and what it slid along has scratched it down to
// the steel. bent.wesl moves the metal itself; this is what's finer than its triangles. All in the
// car's own frame, metres, and always in the same places.
import long_detour::look::around::blots;

/// `tilt`: how the piece here leans. `bare`: how much of the paint is gone, `primer`: how much of it is
/// only scratched. `open`: where the sheet has split and one sees into the dark behind it.
struct Torn { tilt: vec3<f32>, bare: f32, primer: f32, open: f32 }

/// Where the sheet has split along a fold: how far outside the split `at` is, metres, less than 0 in it,
/// on which side of it, and whether there is one. Steel gives way only where it's drawn out most, and never for a whole fold.
fn split(at: vec3<f32>, across: vec3<f32>, strain: f32) -> vec3<f32> {
    let many = length(across);
    let off = (fract(dot(at, across)) - 0.25) / many;
    let jagged = (abs(fract(dot(at, vec3<f32>(23.0, 17.0, -9.0))) - 0.5) - 0.25) * 0.012
        + (abs(fract(dot(at, vec3<f32>(-41.0, 37.0, 29.0))) - 0.5) - 0.25) * 0.006;
    // It gapes in the middle and comes to a point at both ends.
    let wide = 0.03 * (smoothstep(0.55, 1.0, strain) * smoothstep(0.42, 0.72, blots(at * 2.3 + 11.0)) - 0.25);
    return vec3<f32>(abs(off + jagged) - wide, sign(off + jagged), smoothstep(-0.003, 0.001, wide));
}

/// One set of folds: pieces `1 / (2 * length(across))` metres wide. How they lean, 1 or -1 and sharp in
/// between, and how near the fold is, 0 to 1.
fn folds(at: vec3<f32>, across: vec3<f32>, pixel: f32) -> vec2<f32> {
    let many = length(across);
    // Metres from the nearest fold, and on which side.
    let off = (abs(fract(dot(at, across)) - 0.5) - 0.25) / many;
    let soft = max(pixel, 0.004);
    return vec2<f32>(clamp(off / soft, -1.0, 1.0), 1.0 - smoothstep(0.5, 1.5, abs(off) / soft));
}

/// `strain`: how much the metal is squeezed here, 0 to 1.
fn torn(at: vec3<f32>, strain: f32, pixel: f32) -> Torn {
    // No fold is quite straight.
    let bowed = at + 0.07 * (vec3<f32>(blots(at * 3.1), blots(at.zxy * 2.7), blots(at.yzx * 3.5)) - 0.5);
    const ONE: vec3<f32> = vec3<f32>(1.1, 1.9, 3.3);
    const TWO: vec3<f32> = vec3<f32>(-4.3, 2.6, 3.0);
    const SMALL: vec3<f32> = vec3<f32>(5.2, -6.1, 8.3);
    let a = folds(bowed, ONE, pixel);
    let b = folds(bowed, TWO, pixel);
    let c = folds(bowed, SMALL, pixel);
    // The small ones only where it's worst, and not everywhere there.
    let lumpy = blots(at.zyx * 3.3);
    let worst = smoothstep(0.45, 1.0, strain) * smoothstep(0.35, 0.65, lumpy);
    let much = smoothstep(0.06, 0.6, strain);
    let gap = split(bowed, ONE, strain);
    // Its edge is bent up, and bare where it tore.
    let lip = (1.0 - smoothstep(0.0, max(0.014, pixel), gap.x)) * gap.z;
    var out: Torn;
    out.tilt = (normalize(ONE) * a.x * 0.20 + normalize(TWO) * b.x * 0.16 * (0.4 + lumpy)) * much + normalize(SMALL) * c.x * 0.13 * worst;
    let fold = max(max(a.y, b.y) * much, c.y * worst);
    // It slid along something here and there, not everywhere: long scratches in the middle of such a
    // patch, and none a hand's breadth beside it.
    let rubbed = smoothstep(0.50, 0.78, blots(at * vec3<f32>(3.1, 4.3, 1.7) + 7.0) + 0.22 * strain) * much;
    let fine = blots(at * vec3<f32>(130.0, 170.0, 1.6));
    let rough = blots(at * vec3<f32>(37.0, 52.0, 1.1));
    let scratched = smoothstep(0.70, 0.80, (fine * 0.6 + rough * 0.4) * (0.72 + 0.42 * rubbed)) * smoothstep(0.0, 0.3, rubbed);
    // Paint holds on to most of a fold, and flakes off in places.
    let flaked = smoothstep(0.60, 0.70, blots(at * 9.0) * 0.55 + blots(at * 41.0) * 0.30 + 0.22 * strain);
    let far = mix(0.35, 1.0, 1.0 - smoothstep(0.006, 0.02, pixel));
    out.bare = clamp(max(max(fold * flaked, scratched) * far, lip), 0.0, 1.0);
    out.tilt += normalize(ONE) * gap.y * lip * 0.5;
    out.open = (1.0 - smoothstep(-0.5 * pixel, 0.5 * pixel, gap.x)) * gap.z;
    out.primer = clamp(max(flaked * smoothstep(0.55, 0.9, strain) * 0.8, smoothstep(0.62, 0.72, (fine * 0.35 + rough * 0.65) * (0.72 + 0.42 * rubbed)) * smoothstep(0.0, 0.3, rubbed)) * far, 0.0, 1.0);
    return out;
}

/// The same folds and splits for a weak card, without the fine scratches: a third of the noise, which is
/// most of what a wreck costs to paint.
fn torn_plainly(at: vec3<f32>, strain: f32, pixel: f32) -> Torn {
    let bowed = at + 0.07 * (blots(at * 3.1) - 0.5);
    const ONE: vec3<f32> = vec3<f32>(1.1, 1.9, 3.3);
    const TWO: vec3<f32> = vec3<f32>(-4.3, 2.6, 3.0);
    let a = folds(bowed, ONE, pixel);
    let b = folds(bowed, TWO, pixel);
    let much = smoothstep(0.06, 0.6, strain);
    let gap = split(bowed, ONE, strain);
    let lip = (1.0 - smoothstep(0.0, max(0.014, pixel), gap.x)) * gap.z;
    let flaked = smoothstep(0.50, 0.62, blots(at * 12.0) * 0.85 + 0.22 * strain);
    var out: Torn;
    out.tilt = (normalize(ONE) * (a.x * 0.20 + gap.y * lip * 0.5) + normalize(TWO) * b.x * 0.14) * much;
    out.bare = max(max(a.y, b.y) * much * flaked, lip);
    out.primer = flaked * smoothstep(0.55, 0.9, strain) * 0.6;
    out.open = (1.0 - smoothstep(-0.5 * pixel, 0.5 * pixel, gap.x)) * gap.z;
    return out;
}
