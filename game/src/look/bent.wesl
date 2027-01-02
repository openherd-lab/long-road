// A car that has been in a crash. Its physics moves a coarse grid of points (see bend.rs); this
// takes the fine metal along. All in the car's own frame, metres.
import bevy_pbr::render::mesh_functions;

/// How far a point has moved, and how much the metal round it is squeezed or torn, 0 to 1.
/// `glass` is what the windows need to know: see glass.rs. `dirt`: dust and mud on your car, and
/// which way it looks. `sides`: how far it has come since each side of what it mirrors was drawn, and how
/// much of that is seen: see surroundings/sides.rs.
struct Bent { low: vec4<f32>, high: vec4<f32>, glass: vec4<f32>, dirt: vec4<f32>, sides: array<vec4<f32>, 12>, moved: array<vec4<f32>> }
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<storage, read> bent: Bent;

const GRID: vec3<u32> = vec3<u32>(5u, 3u, 9u);
const POINTS: u32 = GRID.x * GRID.y * GRID.z;

/// `strain`: how much the metal is squeezed or torn there, 0 on a whole car. CARBON more on
/// the race car once its nose has broken, and 4 more where that has come off.
struct Metal { position: vec3<f32>, normal: vec3<f32>, colour: vec4<f32>, strain: f32 }

const CARBON: f32 = 10.0;

fn moved(car: u32, at: vec3<f32>) -> vec4<f32> {
    let last = vec3<f32>(GRID - 1u);
    let g = clamp((at - bent.low.xyz) / (bent.high.xyz - bent.low.xyz), vec3<f32>(0.0), vec3<f32>(1.0)) * last;
    let i = min(vec3<u32>(g), GRID - 2u);
    let f = g - vec3<f32>(i);
    let first = car * POINTS + i.x + GRID.x * (i.y + GRID.y * i.z);
    // Each cell is six pieces that stay flat, with hard folds between them, as sheet metal has. From the
    // cell's first corner to its last, along the longest way first. The same as `folded_at` in crates/wreck.
    let more = step(f.yzx, f.xyz);
    let less = 1.0 - more;
    let one = vec3<u32>(min(more, less.zxy));
    let two = vec3<u32>(max(more, less.zxy));
    const STEPS: vec3<u32> = vec3<u32>(1u, GRID.x, GRID.x * GRID.y);
    let most = max(f.x, max(f.y, f.z));
    let least = min(f.x, min(f.y, f.z));
    let middle = f.x + f.y + f.z - most - least;
    return bent.moved[first] * (1.0 - most) + bent.moved[first + dot(one, STEPS)] * (most - middle)
        + bent.moved[first + dot(two, STEPS)] * (middle - least) + bent.moved[first + STEPS.x + STEPS.y + STEPS.z] * least;
}

/// Straight, sharp ridges with flat metal between them, 0 to 1.
fn ridges(at: vec3<f32>, across: vec3<f32>) -> f32 {
    return max(abs(fract(dot(at, across)) - 0.5) * 3.6 - 0.8, 0.0);
}

/// How high the bonnet or the boot stands up. Its sheet keeps its length while the car under it
/// gets shorter, so it buckles along one line across the car, and stays flat before and behind it.
fn buckle(car: u32, at: vec3<f32>) -> f32 {
    let front = at.z < 0.0;
    let near = select(1.15, -0.75, front);
    let end = select(bent.high.z, bent.low.z, front);
    let far = (at.z - near) / (end - near);
    let lid = smoothstep(0.55, 0.68, at.y) * (1.0 - smoothstep(0.60, 0.74, abs(at.x)));
    if (far <= 0.0 || lid <= 0.0) { return 0.0; }
    let shorter = abs(moved(car, vec3<f32>(at.xy, end)).z - moved(car, vec3<f32>(at.xy, near)).z);
    let line = 0.52 + 0.10 * at.x;
    let tent = clamp(min(far / line, (1.0 - far) / (1.0 - line)), 0.0, 1.0);
    // Two halves of a straight sheet, over ends that have come closer; not all of it goes up.
    return lid * tent * 0.34 * sqrt(0.5 * abs(end - near) * max(shorter - 0.03, 0.0));
}

/// Where the lamps sit: how far out, how high, and at which end.
const LAMP: vec2<f32> = vec2<f32>(0.6, 0.62);
/// Metal that has moved this far has broken the lamp in it. The same as `BREAKS` in dents/lamps.rs.
const BREAKS: f32 = 0.12;

/// A car's face, front and rear, is hard parts side by side: lamp, grille, lamp, and the bumper below
/// them in three lengths. They're pushed in and turned, and only the narrow strips between them fold,
/// so a bumper bends in one place like a bar, and glass is never drawn out.
const PARTS: f32 = 0.54;
const BAR: f32 = 0.40;

/// The middle of the lamp or the grille that `at` belongs to, or is above or below.
fn part_of(at: vec3<f32>) -> vec3<f32> {
    let across = round(clamp(at.x / PARTS, -1.0, 1.0)) * PARTS;
    return vec3<f32>(across, LAMP.y, select(bent.low.z + 0.05, bent.high.z - 0.05, at.z > 0.0));
}

/// How stiff it is at `at`, 0 to 1, where `centre` is the middle of its part.
fn stiff(at: vec3<f32>, centre: vec3<f32>) -> f32 {
    let end = abs(at.z - centre.z) * step(0.0, (centre.z - at.z) * sign(at.z));
    let y = smoothstep(0.27, 0.33, at.y) * (1.0 - smoothstep(0.72, 0.78, at.y));
    return y * (1.0 - smoothstep(0.215, 0.265, abs(at.x - centre.x))) * (1.0 - smoothstep(0.20, 0.40, end));
}

/// Where a hard part is now: moved and turned with the metal behind it, but not bent. The bumper and
/// what's above it turn together, and between them it goes straight from one to the other.
fn as_one(car: u32, at: vec3<f32>, centre: vec3<f32>) -> vec3<f32> {
    let right = vec3<f32>(0.2, 0.0, 0.0);
    let low = vec3<f32>(centre.x, BAR, centre.z);
    let under = low + moved(car, low).xyz;
    let over = centre + moved(car, centre).xyz;
    let middle = 0.5 * (low + centre);
    let x = normalize(2.0 * right + moved(car, middle + right).xyz - moved(car, middle - right).xyz);
    let z = normalize(cross(x, over - under));
    let high = smoothstep(0.45, 0.53, at.y);
    return mix(under, over, high) + mat3x3<f32>(x, cross(z, x), z) * (at - mix(low, centre, high));
}

/// Where the metal at `at` is now, with creases where it's squeezed, always in the same places.
fn place(car: u32, at: vec3<f32>, creases: f32) -> vec3<f32> {
    let m = moved(car, at);
    var sheet = at + m.xyz;
    if (creases > 0.0) {
        let one = ridges(at, vec3<f32>(0.5, 0.6, 1.9));
        let two = ridges(at, vec3<f32>(-1.7, 0.9, 1.2));
        let crease = vec3<f32>(0.5 * two, one - 0.7 * two, 0.6 * one);
        sheet += crease * m.w * creases * 0.045 + vec3<f32>(0.0, buckle(car, at), 0.0);
    }
    let part = part_of(at);
    let hard = stiff(at, part);
    if (hard > 0.0) { sheet = mix(sheet, as_one(car, at, part), hard); }
    return sheet;
}

/// Whether the lamp that has a point at `at` is broken. The same answer for all of that lamp.
fn lost(car: u32, at: vec3<f32>) -> bool {
    let centre = vec3<f32>(sign(at.x) * LAMP.x, LAMP.y, select(bent.low.z, bent.high.z, at.z > 0.0));
    return length(moved(car, centre).xyz) > BREAKS;
}

/// 0 for a whole car. Else the car's number from 1, and above that which part it is: 1 the front bumper,
/// 2 the rear one, 3 lamps. See `tag` in bend.rs.
fn hurt(instance: u32) -> u32 {
    let tag = mesh_functions::get_tag(instance);
    return select(tag, 0u, ((tag >> 16u) & 1u) == 1u);
}

fn zigzag(v: f32) -> f32 { return abs(fract(v) - 0.5) * 2.0; }

/// Whether the race car's nose has broken. Its body is carbon: what's left of it stays in flat plates.
fn is_carbon(tag: u32) -> bool { return ((tag >> 17u) & 7u) != 0u; }

/// Where the race car's nose ends at `at`, if that piece of it is off, or nowhere. The same as `piece`
/// in dents/brittle.rs.
fn snapped_at(tag: u32, at: vec3<f32>) -> f32 {
    let piece = select(select(1u, 2u, at.x > 0.33), 0u, at.x < -0.33);
    if (((tag >> (17u + piece)) & 1u) == 0u) { return -100.0; }
    return -1.66 + 0.10 * zigzag(at.x * 3.1 + at.y * 1.7) + 0.05 * zigzag(at.x * 8.3 - at.y * 6.1);
}

/// How far from the middle a wing begins: `WING` in dents/brittle.rs.
const WING: f32 = 0.62;
/// It ends below the windows.
const WING_TOP: f32 = 0.82;

/// Whether `at` is on a front wing that has been torn off. The same as `inside` in dents/brittle.rs.
fn wing_off(tag: u32, at: vec3<f32>) -> bool {
    if (((tag >> select(20u, 21u, at.x > 0.0)) & 1u) == 0u || abs(at.x) < WING || at.y > WING_TOP) { return false; }
    let torn = 0.07 * zigzag(at.y * 4.3) + 0.03 * zigzag(at.y * 11.0);
    return at.z > -1.66 + torn && at.z < -0.70 + torn;
}

/// What's behind a front wing: the side of the engine's bay, and in it the wheel's round housing. How far
/// in it lies at `at`, metres, and how that grows up the car and along it.
fn behind_wing(at: vec3<f32>) -> vec3<f32> {
    const DEEP: f32 = 0.16;
    const RIM: f32 = 0.10;
    let hub = vec2<f32>(at.y - 0.33, at.z + 1.275);
    let away = max(length(hub), 0.01);
    let t = clamp((0.47 - away) / RIM, 0.0, 1.0);
    // Pressed ribs, as such sheet has.
    let rib = at.z * 26.0;
    let steep = -DEEP * 6.0 * t * (1.0 - t) / RIM;
    return vec3<f32>(DEEP * t * t * (3.0 - 2.0 * t), hub / away * steep + vec2<f32>(0.0, 0.35 * cos(rib) * (1.0 - t)));
}

/// `offset` is where this part sits on its car: bumpers are made round their own middle.
fn bend(instance: u32, position: vec3<f32>, normal: vec3<f32>, colour: vec4<f32>) -> Metal {
    let tag = hurt(instance);
    if (tag == 0u) { return Metal(position, normal, colour, 0.0); }
    let car = (tag & 255u) - 1u;
    let part = (tag >> 8u) & 255u;
    // All in one point: nothing of it is drawn.
    if (part == 3u && lost(car, position)) { return Metal(vec3<f32>(0.0), normal, colour, 0.0); }
    let bumper = select(part, 0u, part == 3u);
    let offset = select(vec3<f32>(0.0), vec3<f32>(0.0, select(bent.low.w, bent.high.w, bumper == 2u), select(bent.low.z, bent.high.z, bumper == 2u)), bumper > 0u);
    var at = position + offset;
    // What's ahead of the edge is pressed into it: one sees the dark inside there, and no hole.
    let edge = snapped_at(tag, at);
    let no_wing = wing_off(tag, at);
    let off = at.z < edge || no_wing;
    at.z = max(at.z, edge);
    var facing = normal;
    if (no_wing) {
        let housing = behind_wing(at);
        let out = sign(at.x);
        facing = normalize(vec3<f32>(out, housing.yz));
        // The wing's inner side goes behind it and still faces inwards: between two corners that face
        // opposite ways lies one with no direction at all.
        let inner = dot(normal, facing) < 0.0;
        at.x = out * (WING - housing.x - select(0.0, 0.02, inner));
        facing *= select(1.0, -1.0, inner);
    }
    // Bumpers and glass are too stiff for creases, and the cabin holds.
    let creases = select(1.0 - smoothstep(0.82, 0.95, at.y), 0.0, part > 0u || is_carbon(tag));
    let here = place(car, at, creases);
    // How the sheet turns, from two spots beside it on the sheet.
    const STEP: f32 = 0.012;
    let aside = normalize(cross(facing, select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(1.0, 0.0, 0.0), abs(facing.y) > 0.8)));
    let along = cross(facing, aside);
    let turned = cross(place(car, at + aside * STEP, creases) - here, place(car, at + along * STEP, creases) - here);
    // Folded over itself it has no side any more: keep the old one.
    let folded = select(facing, normalize(turned), dot(turned, turned) > 1e-14);
    // Never quite over to the other side: between two corners that look opposite ways lies one with
    // no direction at all, and its light is no number.
    let n = normalize(folded + facing * 1.1 * max(0.15 - dot(folded, facing), 0.0));
    let strain = clamp(moved(car, at).w, 0.0, 1.0);
    let worn = min(strain * 1.4, 1.0);
    // A bumper's transform already has what its middle moved: see dents/bumpers.rs.
    let carried = select(vec3<f32>(0.0), moved(car, offset).xyz, bumper > 0u);
    return Metal(here - offset - carried, n, vec4<f32>(colour.rgb * (1.0 - 0.15 * worn), colour.a), select(strain, 4.0, off) + select(0.0, CARBON, is_carbon(tag)));
}
