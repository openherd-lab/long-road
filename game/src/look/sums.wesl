// Powers that are a number on every graphics card. WGSL's own works `x` to the `y` out as
// exp2(y * log2(x)), and nothing below zero has a logarithm: some cards give the right answer anyway,
// others give "not a number", and the glow spreads one such pixel over the whole picture. A `1.0 - dot(…)`
// of two unit vectors can come out just below zero, too. So shaders use these, and a test sees to it.

fn squared(x: f32) -> f32 { return x * x; }

/// `x` to the `y`. Anything below zero counts as nothing.
fn power(x: f32, y: f32) -> f32 { return pow(max(x, 1e-9), y); }

/// The same for a colour.
fn power3(x: vec3<f32>, y: vec3<f32>) -> vec3<f32> { return pow(max(x, vec3<f32>(1e-9)), y); }
