// What a camera and an eye add to the finished picture. `shade`: how much of the sky things near
// each place hide from it, after "Screen Space Indirect Lighting with Visibility Bitmask" (Therrien,
// Levesque, Gilet, 2023). `soften`: its grain away. `finish`: the shade onto the
// picture, blur at speed, a flare, contrast and colour.
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;
import long_detour::look::lens::{through, lines};
import long_detour::look::enlarge::{as_drawn, enlarged};
import long_detour::look::film::developed;

struct Picture {
    before: mat4x4<f32>,
    car: mat4x4<f32>,
    lens: vec4<f32>,
    sun: vec4<f32>,
    goal: vec4<f32>,
    look: vec4<f32>,
    from_car: mat4x4<f32>,
    hubs: array<vec4<f32>, 4>,
    axles: array<vec4<f32>, 4>,
    up: vec4<f32>,
    sunward: vec4<f32>,
    mist: vec4<f32>,
    /// What part of the picture's width and height the scene is drawn at, and that in pixels.
    scene: vec4<f32>,
    /// How much the shade is lifted, contrast, how bright its middle grey becomes, how much it's sharpened.
    film: vec4<f32>,
}

@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(1) var shades: texture_2d<f32>;
@group(0) @binding(2) var smoothly: sampler;
@if(MULTISAMPLED)
@group(0) @binding(3) var depth: texture_depth_multisampled_2d;
@if(!MULTISAMPLED)
@group(0) @binding(3) var depth: texture_depth_2d;
@group(0) @binding(4) var<uniform> u: Picture;

const PI: f32 = 3.14159265;

fn depth_at(uv: vec2<f32>) -> f32 {
    return textureLoad(depth, vec2<i32>(clamp(uv, vec2<f32>(0.0), vec2<f32>(0.9999)) * u.scene.zw), 0);
}

/// Where that is, in metres from the camera: right, up, and -z ahead. The sky is far away.
fn place(uv: vec2<f32>, d: f32) -> vec3<f32> {
    let far = u.lens.z / max(d, 0.00001);
    return vec3<f32>((uv.x * 2.0 - 1.0) * u.lens.x * far, (1.0 - uv.y * 2.0) * u.lens.y * far, -far);
}

fn clip(uv: vec2<f32>, d: f32) -> vec4<f32> { return vec4<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0, d, 1.0); }

/// 1 on your car. The road begins just under it.
fn on_car(uv: vec2<f32>, d: f32) -> f32 {
    if (d <= 0.0) { return 0.0; }
    let h = u.car * clip(uv, d);
    let p = abs(h.xyz / h.w - vec3<f32>(0.0, 0.89, 0.0));
    return f32(p.x < 1.15 && p.y < 0.82 && p.z < 2.6);
}

/// Another for each pixel, evenly spread among neighbours.
fn grain(p: vec2<f32>) -> f32 { return fract(52.9829189 * fract(dot(p, vec2<f32>(0.06711056, 0.00583715)))); }

const SLICES: i32 = 2;
const STEPS: i32 = 4;
/// How far something can be and still shade a place, and how thick it's taken to be. Metres.
const REACH: f32 = 0.8;
const THICK: f32 = 0.35;

/// The picture at half the size, one look each: how far off it is, and whether it's your car. The
/// shade looks round in that, which is much less to read than all samples of the whole depth.
@fragment
fn halve(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    // `in.uv` lies between two pixels: by rounding each row got one or the other, and flat ground had bands.
    let d = textureLoad(depth, min(vec2<i32>(in.position.xy) * 2, vec2<i32>(u.scene.zw) - 1), 0);
    let far = min(u.lens.z / max(d, 0.00001), 60000.0);
    // The texture has 16 bits, too few for how a road slopes. They hold eighths of a metre without
    // loss up to 128, farther than the shade goes, and the rest goes beside it.
    let most = select(far, floor(far * 8.0) / 8.0, far < 128.0);
    return vec4<f32>(1.0, most, on_car(in.uv, d), far - most);
}

/// Where the half-size picture has something at `uv`, metres from the camera as in `place`.
fn spot(uv: vec2<f32>) -> vec3<f32> {
    let size = vec2<f32>(textureDimensions(shades));
    let at = vec2<i32>(clamp(uv, vec2<f32>(0.0), vec2<f32>(0.9999)) * size);
    let one = textureLoad(shades, at, 0);
    let far = one.g + one.a;
    // The middle of the scene's pixel that `halve` took, not of this one, or a flat road is a staircase.
    let middle = (min(vec2<f32>(at) * 2.0, u.scene.zw - 1.0) + 0.5) / u.scene.zw;
    return vec3<f32>((middle.x * 2.0 - 1.0) * u.lens.x * far, (1.0 - middle.y * 2.0) * u.lens.y * far, -far);
}

/// The way the surface faces, from the nearer neighbour on each side.
fn facing(uv: vec2<f32>, p: vec3<f32>, px: vec2<f32>) -> vec3<f32> {
    let x = vec2<f32>(px.x, 0.0);
    let y = vec2<f32>(0.0, px.y);
    let r = spot(uv + x) - p;
    let l = p - spot(uv - x);
    let b = spot(uv + y) - p;
    let t = p - spot(uv - y);
    // At the picture's edge there's no neighbour: that one is the place itself, and a length of 0 has no way.
    let across = select(l, r, (abs(r.z) < abs(l.z) || uv.x < px.x) && uv.x + px.x < 1.0);
    let down = select(t, b, (abs(b.z) < abs(t.z) || uv.y < px.y) && uv.y + px.y < 1.0);
    return normalize(cross(down, across));
}

/// Which of 32 parts of the half circle over a place lie between two angles, both 0 to 1.
fn parts(a: f32, b: f32) -> u32 {
    let first = u32(clamp(a, 0.0, 1.0) * 32.0);
    let many = u32(ceil(clamp(b - a, 0.0, 1.0) * 32.0));
    if (many == 0u || first > 31u) { return 0u; }
    return (0xffffffffu >> (32u - min(many, 32u))) << first;
}

@fragment
fn shade(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let uv = in.uv;
    let here = textureLoad(shades, vec2<i32>(in.position.xy), 0);
    let far = here.g;
    let car = here.b;
    // Farther off it's finer than a pixel, and lost in the haze.
    if (far > 70.0) { return vec4<f32>(1.0, far, car, 1.0); }
    let p = spot(uv);
    let px = 1.0 / vec2<f32>(textureDimensions(shades));
    let n = facing(uv, p, px);
    let v = normalize(-p);
    // That far on the screen, as a part of its height.
    let wide = min(REACH / (far * u.lens.y * 2.0), 0.16);
    let dice = grain(in.position.xy);
    var open = 0.0;
    for (var s = 0; s < SLICES; s++) {
        let turn = (f32(s) + dice) * PI / f32(SLICES);
        let way = vec2<f32>(cos(turn), sin(turn));
        let side = vec3<f32>(way.x, -way.y, 0.0);
        let axis = normalize(cross(side, v));
        let flat_ = n - axis * dot(n, axis);
        let long = max(length(flat_), 0.0001);
        let tangent = cross(v, axis);
        let tilt = atan2(dot(flat_, tangent), dot(flat_, v));
        var hidden = 0u;
        for (var hand = -1.0; hand < 2.0; hand += 2.0) {
            for (var i = 0; i < STEPS; i++) {
                let k = (f32(i) + fract(dice * 7.0 + 0.5)) / f32(STEPS);
                let at = uv + hand * way * vec2<f32>(1.0 / u.lens.w, 1.0) * (wide * k * k + px.y);
                if (any(at < vec2<f32>(0.0)) || any(at > vec2<f32>(1.0))) { break; }
                let q = spot(at) - p;
                let apart = length(q);
                if (apart > REACH * 1.5) { continue; }
                let front = atan2(dot(q, tangent), dot(q, v));
                let behind = q - v * THICK;
                let back = atan2(dot(behind, tangent), dot(behind, v));
                let a = (front - tilt) / PI + 0.5;
                let b = (back - tilt) / PI + 0.5;
                hidden |= parts(min(a, b), max(a, b));
            }
        }
        open += 1.0 - f32(countOneBits(hidden)) / 32.0;
    }
    open /= f32(SLICES);
    open = mix(open, 1.0, smoothstep(35.0, 70.0, far));
    return vec4<f32>(open, far, car, 1.0);
}

/// How much two places belong together, by how far off they are.
fn same(a: f32, b: f32) -> f32 { return max(1.0 - abs(a - b) / (0.03 * min(a, b) + 0.05), 0.0); }

@fragment
fn soften(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let here = vec2<i32>(in.position.xy);
    let most = vec2<i32>(textureDimensions(shades)) - 1;
    let middle = textureLoad(shades, here, 0);
    var sum = middle.r;
    var all_ = 1.0;
    var around = middle.r;
    for (var y = -2; y <= 2; y++) {
        for (var x = -2; x <= 2; x++) {
            if (x == 0 && y == 0) { continue; }
            let one = textureLoad(shades, clamp(here + vec2<i32>(x, y), vec2<i32>(0), most), 0);
            let w = same(middle.g, one.g);
            sum += one.r * w;
            all_ += w;
            around += one.r;
        }
    }
    // A gap between leaves has nobody at its own distance to ask, and would be a black dot.
    let open = mix(around / 25.0, sum / all_, clamp((all_ - 1.0) / 5.0, 0.0, 1.0));
    return vec4<f32>(open, middle.g, middle.b, 1.0);
}

/// How open to the light it is at `uv`, `far` metres off: of the four nearest answers, those that
/// belong to what's here.
fn open_at(uv: vec2<f32>, far: f32) -> f32 {
    let size = vec2<f32>(textureDimensions(shades));
    let at = uv * size - 0.5;
    let f = fract(at);
    var sum = 0.0;
    var all_ = 0.0;
    for (var i = 0; i < 4; i++) {
        let o = vec2<i32>(i & 1, i >> 1u);
        let one = textureLoad(shades, clamp(vec2<i32>(floor(at)) + o, vec2<i32>(0), vec2<i32>(size) - 1), 0);
        let b = mix(1.0 - f, f, vec2<f32>(o));
        let w = b.x * b.y * same(far, one.g) + 0.0001;
        sum += one.r * w;
        all_ += w;
    }
    // At arm's length, from the driver's seat, the half-size picture shows as stairs round everything, and as
    // night behind the wheel.
    return mix(1.0, sum / all_, smoothstep(0.9, 2.2, far));
}

/// Only the sky's light is missing in the shade. What the sun or a lamp shines on stays bright.
fn shaded(c: vec3<f32>, open: f32) -> vec3<f32> {
    let light = dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
    return c * mix(open, 1.0, smoothstep(0.35, 1.6, light));
}

fn scene_at(uv: vec2<f32>) -> vec3<f32> { return as_drawn(picture, smoothly, uv, u.scene); }
fn pixel_at(uv: vec2<f32>) -> vec3<f32> { return enlarged(picture, smoothly, uv, u.scene); }

/// A little sharper than it came, more where there's little contrast, as AMD's CAS does it: the
/// game is drawn smaller than it's shown.
fn sharpened(uv: vec2<f32>) -> vec3<f32> {
    let px = 1.0 / u.scene.zw;
    let c = pixel_at(uv);
    let n = scene_at(uv - vec2<f32>(0.0, px.y));
    let s = scene_at(uv + vec2<f32>(0.0, px.y));
    let e = scene_at(uv + vec2<f32>(px.x, 0.0));
    let w = scene_at(uv - vec2<f32>(px.x, 0.0));
    let low = min(c, min(min(n, s), min(e, w)));
    let high = max(c, max(max(n, s), max(e, w)));
    let even = sqrt(clamp(low / max(high, vec3<f32>(0.0001)), vec3<f32>(0.0), vec3<f32>(1.0)));
    let k = -u.film.w * even;
    return clamp((c + (n + s + e + w) * k) / (1.0 + 4.0 * k), low * 0.9, high * 1.1);
}

/// Which of your wheels is here, or -1; and where on your car that is, metres.
fn wheel_at(uv: vec2<f32>, d: f32) -> vec4<f32> {
    if (d <= 0.0) { return vec4<f32>(0.0, 0.0, 0.0, -1.0); }
    let h = u.car * clip(uv, d);
    let p = h.xyz / h.w;
    for (var i = 0; i < 4; i++) {
        let q = p - u.hubs[i].xyz;
        let across = dot(q, u.axles[i].xyz);
        // As wide and as large as a tyre: the wing over it begins further out.
        if (abs(across) < 0.17 && dot(q, q) - across * across < 0.1156) { return vec4<f32>(p, f32(i)); }
    }
    return vec4<f32>(0.0, 0.0, 0.0, -1.0);
}

/// A wheel that turns while the shutter is open: each place on it is smeared along its own circle
/// round the hub, as far as it turns. What lies between the spokes goes along, as nobody can tell.
fn spun(at: vec4<f32>, pixel: vec2<f32>, sharp: vec3<f32>) -> vec3<f32> {
    let i = i32(at.w);
    let hub = u.hubs[i];
    let axle = u.axles[i].xyz;
    let q = at.xyz - hub.xyz;
    let out = q - axle * dot(q, axle);
    let side = cross(axle, out);
    let taps = ceil(clamp(abs(hub.w) * length(out) * 45.0, 3.0, 12.0));
    let dice = grain(pixel);
    var sum = sharp;
    var all_ = 1.0;
    for (var n = 0; n < 12; n++) {
        let k = f32(n);
        if (k >= taps) { break; }
        let turn = hub.w * ((k + dice) / taps - 0.5);
        let c = u.from_car * vec4<f32>(at.xyz + out * (cos(turn) - 1.0) + side * sin(turn), 1.0);
        let there = c.xy / c.w * vec2<f32>(0.5, -0.5) + 0.5;
        // Behind the wing, or outside the picture.
        if (any(there < vec2<f32>(0.0)) || any(there > vec2<f32>(1.0))) { continue; }
        if (wheel_at(there, depth_at(there)).w != at.w) { continue; }
        let one = scene_at(there);
        sum += shaded(min(one, vec3<f32>(20.0)), textureSampleLevel(shades, smoothly, there, 0.0).r);
        all_ += 1.0;
    }
    return sum / all_;
}

/// Looks along a streak: as many as it's long, between these; with the boost it's longer.
const FEWEST: f32 = 4.0;
const MOST: f32 = 14.0;
const BOOSTED: f32 = 16.0;

/// How much of the blur there is at `uv`. We follow with our eyes what we drive towards, so it's sharp round
/// there, and so are the road before the car and behind it: below, what's to the side counts for less.
fn beside(uv: vec2<f32>) -> f32 {
    var off = (uv - u.goal.xy) * vec2<f32>(u.lens.w, 1.0);
    off *= mix(vec2<f32>(1.0), vec2<f32>(0.5, 0.45), smoothstep(0.0, 0.12, off.y));
    return mix(1.0, smoothstep(0.12, 0.60, length(off)), u.goal.z);
}

/// The picture at `uv` as a shutter sees it that's open for a while: the world goes by, your car
/// goes along with us.
fn streaked(uv: vec2<f32>, pixel: vec2<f32>) -> vec3<f32> {
    let d = depth_at(uv);
    var open = 1.0;
    if (d > 0.0) { open = open_at(uv, u.lens.z / d); }
    let was = u.before * clip(uv, d);
    let boost = u.axles[3].w; var way = vec2<f32>(0.0);
    if (was.w > 0.0 && on_car(uv, d) < 0.5) {
        way = (uv - (was.xy / was.w * vec2<f32>(0.5, -0.5) + 0.5)) * u.look.x * beside(uv);
        // The boost draws everything out of where we go, the sky as well, and more towards the edges.
        way += (uv - u.goal.xy) * 0.14 * boost * smoothstep(0.05, 0.6, length((uv - u.goal.xy) * vec2<f32>(u.lens.w, 1.0))) * u.goal.z;
    }
    let long = length(way * vec2<f32>(u.lens.w, 1.0));
    if (long < 0.0015) {
        let sharp = shaded(sharpened(uv), open);
        if (abs(u.hubs[2].w) + abs(u.hubs[0].w) < 0.04 || on_car(uv, d) < 0.5) { return sharp; }
        let wheel = wheel_at(uv, d);
        if (wheel.w < 0.0) { return sharp; }
        return spun(wheel, pixel, sharp);
    }
    way *= min(long, mix(0.13, 0.17, boost)) / long;
    let taps = ceil(clamp(long * 130.0, FEWEST, mix(MOST, BOOSTED, boost)));
    var sum = shaded(pixel_at(uv), open);
    var all_ = vec3<f32>(1.0);
    let dice = grain(pixel);
    for (var n = 0; n < i32(BOOSTED); n++) {
        let i = f32(n);
        if (i >= taps) { break; }
        let along = (i + dice) / taps - 0.5; let at = uv + way * along;
        if (any(at < vec2<f32>(0.0)) || any(at > vec2<f32>(1.0))) { continue; }
        // Your car doesn't smear into what goes by behind it.
        let there = textureSampleLevel(shades, smoothly, at, 0.0);
        if (there.b > 0.01) { continue; }
        let part = vec3<f32>(1.0 + 1.2 * along * boost, 1.0, 1.0 - 1.2 * along * boost); // Red lies further out.
        sum += shaded(min(scene_at(at), vec3<f32>(20.0)), there.r) * part;
        all_ += part;
    }
    return sum / all_;
}

/// What the lens makes of the sun: a wide thin streak, and its own glasses mirrored on a line
/// through the middle.
fn flare(uv: vec2<f32>) -> vec3<f32> {
    if (u.sun.z <= 0.0) { return vec3<f32>(0.0); }
    var seen = 0.0;
    for (var i = 0; i < 9; i++) {
        let at = u.sun.xy + (vec2<f32>(f32(i % 3), f32(i / 3)) - 1.0) * 0.008;
        if (all(at > vec2<f32>(0.0)) && all(at < vec2<f32>(1.0))) { seen += f32(depth_at(at) <= 0.0) / 9.0; }
    }
    if (seen <= 0.0) { return vec3<f32>(0.0); }
    let wide = vec2<f32>(u.lens.w, 1.0);
    let to = (uv - u.sun.xy) * wide;
    var sum = vec3<f32>(1.0, 0.62, 0.35) * 0.35 * exp(-abs(to.y) * 160.0 - abs(to.x) * 2.2);
    let line = (0.5 - u.sun.xy) * wide;
    for (var i = 0; i < 5; i++) {
        let k = vec4<f32>(0.55, 0.9, 1.35, 1.7)[i % 4] + 0.5 * f32(i / 4);
        let size = vec4<f32>(0.02, 0.045, 0.03, 0.09)[i % 4];
        let r = length(to - line * k) / size;
        let tint = mix(vec3<f32>(1.0, 0.55, 0.25), vec3<f32>(0.35, 0.65, 1.0), f32(i) / 4.0);
        sum += tint * 0.05 * (1.0 - smoothstep(0.75, 1.0, r)) * (0.5 + 0.5 * r * r);
    }
    return sum * seen * u.sun.z;
}

/// How high the mist reaches before it's a third as thick. Metres.
const LAYER: f32 = 2.2;

/// `c` through the mist between us and it. How much of it a look goes through has an exact answer, as
/// it thins out evenly upwards (Inigo Quilez, "Better fog", after Crytek).
fn misty(c: vec3<f32>, uv: vec2<f32>) -> vec3<f32> {
    let p = place(uv, depth_at(uv));
    let far = length(p);
    let way = p / far;
    let rise = dot(way, u.up.xyz);
    // Level, the formula would divide by nothing.
    let climb = select(rise, select(-0.0005, 0.0005, rise >= 0.0), abs(rise) < 0.0005);
    // None near us: it would only take the colour from the car and the grass.
    let long = min(far, 420.0);
    let near = min(long, 24.0);
    let fall = climb / LAYER;
    let amount = u.sunward.w * exp(-max(u.up.w, 0.0) / LAYER) * (exp(-near * fall) - exp(-long * fall)) / fall;
    let clear = exp(-min(amount, 0.9));
    let away = acos(clamp(dot(way, u.sunward.xyz), -1.0, 1.0));
    let sun = vec3<f32>(2.05, 1.32, 0.70) * exp(-away * 2.1) + vec3<f32>(3.0, 1.7, 0.6) * exp(-away * 8.0);
    return c * clear + (u.mist.rgb + sun * u.mist.w) * (1.0 - clear);
}

@fragment
fn finish(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let glass = through(in.uv, u.goal.xy, u.lens.w, u.goal.w, u.look.w);
    let uv = glass.xy;
    let pixel = in.position.xy + (uv - in.uv) * vec2<f32>(textureDimensions(picture));
    var c = (misty(max(streaked(uv, pixel), vec3<f32>(0.0)), uv) * u.look.z + flare(uv)) * glass.z;
    let size = vec2<f32>(textureDimensions(picture));
    let flies = lines(in.uv, u.goal.xy, u.lens.w, u.lens.y, u.axles[0].w, u.axles[1].w, size.y) * u.goal.z;
    if (flies > 0.0 && on_car(in.uv, depth_at(in.uv)) < 0.5) { c += (c * 0.6 + u.mist.rgb * 0.9) * flies * u.axles[2].w; }
    c = developed(c, u.film, u.sun.w, u.look.y);
    // Towards the corners a lens gets less light.
    let out = (in.uv - 0.5) * vec2<f32>(1.0, 0.9);
    c *= 1.0 - 0.75 * dot(out, out);
    c *= 1.0 + (grain(in.position.xy + fract(u.look.w * 7.0) * 97.0) - 0.5) * 0.035;
    // How much of the sun's shafts stands between us and it: they're added next, from the engine.
    var share = 1.0;
    if (u.sun.z > 0.0) { share = 1.0 - exp(-length(place(uv, depth_at(uv))) / 40.0); }
    return vec4<f32>(c, share);
}
