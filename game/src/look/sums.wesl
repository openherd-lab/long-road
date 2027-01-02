// Sums that come out right on every graphics card. `pow` of a number below zero is no number on some, even with
// a whole power, and elsewhere all looks well: parts of the road were black there, and we never saw it. Rounding
// is enough: 1 less a product of two directions may be a hair below zero. A test in look/mod.rs looks for `pow`.

const LEAST: f32 = 1e-10;

/// `x` to the power of `by`, and 0 below 0.
fn power(x: f32, by: f32) -> f32 { return pow(max(x, LEAST), by); }

fn power3(x: vec3<f32>, by: vec3<f32>) -> vec3<f32> { return pow(max(x, vec3<f32>(LEAST)), by); }

/// Right for what's below zero too.
fn squared(x: f32) -> f32 { return x * x; }

/// The direction halfway between two. Two that are opposite have none, and a length of 0 gives no number.
fn halfway(a: vec3<f32>, b: vec3<f32>) -> vec3<f32> { return normalize(a + b + vec3<f32>(0.0, 1e-5, 0.0)); }
