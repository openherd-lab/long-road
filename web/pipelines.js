// Has the graphics driver compile the game's shaders in the background. The game asks for each
// pipeline in the moment it needs it, and the first time on a computer the picture would stand still
// until it's compiled: some ten seconds in all. Here every request goes to WebGPU's own way of
// compiling in the background, and what isn't ready yet is left out of the picture until it is.
// `?plain` in the address goes without, for comparing and for counting (`speed.mjs`).
//
// Those a picture is waiting for go first, and the road shows as soon as it has them: some 50 of 84.
// The others follow one at a time while you drive, first those that a picture needs. Never all at once:
// the mirror alone asks for some twenty in one frame, and the browser then took nothing more from the
// game until they were done, so that everything stood still.

/** Stands for a pipeline that may still be compiling; the game only ever hands it back to us. */
class Later {
  ready = null;
  /** Starts compiling it; null once it has. */
  start = null;
  needed = false;
  /** Whether it's for the mirror. That has one sample in a pixel, and what you see has four, on every setting with a mirror. */
  mirrored = false;
}
/** Whether what you see has four. If not, nothing tells the mirror's apart. It never goes back to one in a visit: `sky.rs`. */
let fine = false;
/** So many compile at once while you drive. More would be sooner done, but get in the game's way: see docs/speed.md. */
const BESIDE = 1;
/** Asked for, but not yet begun: those a picture needs, and those nobody waits for. */
const urgent = new Set();
const queue = new Set();
let running = 0;
/** How many a picture is waiting for. */
let missing = 0;
/** Whether any has been waited for yet: before, the game hasn't drawn a thing. */
let wanted = false;
let loading = true;
/** What the game gives the graphics card its work through. */
let card = null;
/** All a picture needs begins at once: behind the loading page, and when nearly every shader is new. */
let hurries = true;

const go = later => {
  const { start } = later;
  later.start = null;
  urgent.delete(later);
  queue.delete(later);
  running += 1;
  start().finally(() => { running -= 1; fill(); });
};
/** The next ones. In a hurry `need` begins all at once, and those nobody waits for can wait. */
const fill = () => {
  while (!hurries && running < BESIDE) {
    const [next] = urgent.size ? urgent : queue;
    if (!next) return;
    go(next);
  }
};
const need = later => {
  if (later.needed) return;
  later.needed = true;
  wanted = true;
  missing += 1;
  later.done.finally(() => { missing -= 1; });
  if (!later.start) return;
  if (hurries) return void go(later);
  queue.delete(later);
  urgent.add(later);
  fill();
};

// It sends each change to the graphics card only once. Left out for lack of its shader, that change would
// be lost for good. It's small, and asked for behind the loading page, so the game waits for it.
const NEVER_LEFT_OUT = new Set(['sparse buffer update pipeline']);
/**
 * Whether it takes the whole picture and hands it on: no corners of its own, and no depth. Left out, it would hand on
 * an empty one, and all would be black until it's compiled. So one that's asked for only while you drive, or for
 * another graphics setting, is waited for. Not the glow's: they draw into small textures of their own, and the last
 * is laid over the picture. Without them there's no glow for a moment, and that's all.
 */
const handsOn = what => what.vertex && !what.vertex.buffers?.length && !what.depthStencil
  && !what.fragment?.targets?.some(target => target?.blend || target?.format === 'rg11b10ufloat');
/** One of those that no picture may have needed yet when the road is ready to show. It waits for this, too. */
const COMES_LATER = 'light_shafts_composite_pipeline';

for (const kind of ['Render', 'Compute']) {
  const make = GPUDevice.prototype[`create${kind}PipelineAsync`];
  const atOnce = GPUDevice.prototype[`create${kind}Pipeline`];
  GPUDevice.prototype[`create${kind}Pipeline`] = function (what) {
    card = this.queue;
    if (NEVER_LEFT_OUT.has(what.label) || (!loading && handsOn(what))) return atOnce.call(this, what);
    const later = new Later();
    if (/mesh_pipeline/.test(what.label)) {
      later.mirrored = what.multisample?.count !== 4;
      fine ||= !later.mirrored;
    }
    later.done = new Promise(done => {
      later.start = () => make.call(this, what)
        .then(pipeline => { later.ready = pipeline; }, error => console.error(what.label, error.message))
        .finally(done);
    });
    // The engine asks for a dozen compute shaders that it only might need, and the game never uses them.
    // One took the browser some seconds just as the road showed, and everything stood still. So these
    // wait until something does use them: `need`.
    if (kind === 'Render') {
      queue.add(later);
      fill();
    }
    if (what.label === COMES_LATER) need(later);
    return later;
  };
}

// A shader that's built still takes the graphics card up to a third of a second the first time it's used.
// The mirror brings ten at once, and everything stood still for over two seconds. So while you drive the card
// meets one of the mirror's, and the next only when it's done with that. What you look at yourself never waits.
const met = new WeakSet();
let meets = false;
const meet = later => {
  if (!later.mirrored || !fine || met.has(later)) return true;
  if (meets && !hurries) return false;
  met.add(later);
  if (hurries) return true;
  meets = true;
  // By the next frame this one's work has been handed over.
  next(() => card.onSubmittedWorkDone().catch(() => {}).then(() => { meets = false; }));
  return true;
};

// Passes whose pipeline isn't ready: what they draw is left out.
const idle = new WeakSet();
for (const [pass, draws] of [
  [GPURenderPassEncoder, ['draw', 'drawIndexed', 'drawIndirect', 'drawIndexedIndirect']],
  [GPUComputePassEncoder, ['dispatchWorkgroups', 'dispatchWorkgroupsIndirect']],
]) {
  const { setPipeline } = pass.prototype;
  pass.prototype.setPipeline = function (later) {
    const pipeline = later instanceof Later ? later.ready : later;
    if (!pipeline) {
      need(later);
      return void idle.add(this);
    }
    if (later instanceof Later && !meet(later)) return void idle.add(this);
    idle.delete(this);
    setPipeline.call(this, pipeline);
  };
  for (const name of draws) {
    const draw = pass.prototype[name];
    pass.prototype[name] = function (...a) {
      if (!idle.has(this)) draw.apply(this, a);
    };
  }
}

// While it loads, the game waits for them: its first frames would be half empty. A few it may have at
// once, behind the loading page: it asks for a third of its pipelines only in the second frame, and
// those can then compile beside the first ones instead of after them.
let early = 3;
const next = window.requestAnimationFrame.bind(window);
const cancel = window.cancelAnimationFrame.bind(window);
// A frame that waits is asked for again and gets a new number; the game may cancel it by the first.
const numbers = new Map();
window.requestAnimationFrame = callback => {
  const first = next(function turn(time) {
    if (loading && missing && early-- <= 0) return void numbers.set(first, next(turn));
    numbers.delete(first);
    callback(time);
  });
  return first;
};
window.cancelAnimationFrame = number => {
  cancel(numbers.get(number) ?? number);
  numbers.delete(number);
};

/**
 * When nothing was missing for so many milliseconds, and some frames in a row, or after so long that something is
 * wrong. Frames alone won't do: a browser without the screen's limit went through a dozen before the game had
 * asked for its first shader, and then the picture stayed empty.
 */
const complete = (calm, frames = 12, longest = 60_000) => {
  const end = performance.now() + longest;
  let [since, count] = [performance.now(), 0];
  return new Promise(done => {
    next(function look() {
      const now = performance.now();
      if (missing || !wanted) [since, count] = [now, 0];
      count += 1;
      if ((count <= frames || now - since < calm) && now < end) return void next(look);
      done();
    });
  });
};

/** When the picture lacks nothing, and the road may show. */
export async function settled() {
  await complete(200);
  loading = hurries = false;
  fill();
}

/**
 * For a new place, while the picture is dark: nobody sees it stand still, so the card may meet everything at
 * once that's drawn there, the mirror's shaders too. Resolves once nothing is missing, or after `longest`
 * milliseconds: then it's light, and the rest comes one at a time.
 */
window.longDetourAllAtOnce = async longest => {
  if (loading || hurries) return;
  hurries = true;
  for (const later of [...urgent]) go(later);
  await complete(100, 4, longest);
  hurries = false;
  fill();
};

// Another graphics setting needs nearly all shaders anew. One after the other, the road and the car
// would be missing for seconds. The game asks for them over some frames, so it takes longer to be sure.
let switches = 0;
window.addEventListener('long-detour-quality', async () => {
  if (loading) return;
  const mine = ++switches;
  hurries = true;
  fine = false;
  for (const later of [...urgent]) go(later);
  await complete(1000, 60);
  if (mine !== switches) return;
  hurries = false;
  fill();
});
