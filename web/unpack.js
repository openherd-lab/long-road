// The pictures are unpacked while the rest still loads, by several helpers at once: the game would do it
// one after the other, and nothing could show meanwhile. They're small programs of their own, from
// crates/unpack, so each picture comes out just as the game would make it.

/** More wouldn't be quicker: the largest picture takes as long as all others together do on four. */
const MOST = 4;
/**
 * Milliseconds without a word from any of them while there's work: then something is wrong, and the game
 * does the rest. On a slow computer the largest picture alone may take some seconds.
 */
const PATIENCE = 8000;

/**
 * Which smaller copies the game wants of a picture, by its name: 1 as of colours, 2 as of other numbers, which
 * are slopes, depths and how rough something is, 0 for none. If it's wrong, the game makes them itself.
 * 4 more, and they're squeezed to a quarter: the colours of what's solid, where the graphics card reads that.
 */
export const copies = (name, squeezes = false) => {
  if (/sky\.webp$/.test(name)) return 0;
  if (/([_-]n|_orm|-deep)\.webp$/.test(name)) return 2;
  const leaves = /^(verge|plants)\/|^scans\/(fern|shrub)/.test(name) && !/-(bark|far)\.webp$/.test(name);
  return squeezes && !leaves ? 5 : 1;
};

// What each helper does. It gets the program first, and then one picture after the other. Told to rest,
// it lets go of the program and its memory.
function help() {
  let program;
  onmessage = async ({ data }) => {
    if (data === 'rest') {
      program = null;
      return;
    }
    if (data instanceof WebAssembly.Module) {
      program = WebAssembly.instantiate(data).then(({ exports }) => { exports._initialize?.(); return exports; });
      return;
    }
    try {
      const { unpack_room: room, unpack_it: open, unpack_size: size, memory } = await program;
      const { webp, copies } = data;
      const at = room(webp.length);
      new Uint8Array(memory.buffer, at, webp.length).set(webp);
      const from = open(copies);
      const picture = new Uint8Array(memory.buffer, from, size()).slice();
      postMessage(picture, [picture.buffer]);
    } catch {
      postMessage(null);
    }
  };
}

/** The same on the page itself, for when no helper could. */
export const here = program => async (webp, copies) => {
  const { exports } = await WebAssembly.instantiate(await program);
  exports._initialize?.();
  const at = exports.unpack_room(webp.length);
  new Uint8Array(exports.memory.buffer, at, webp.length).set(webp);
  const from = exports.unpack_it(copies);
  return new Uint8Array(exports.memory.buffer, from, exports.unpack_size()).slice();
};

/** What only the graphics card needs to see: all but leaves, whose small copies the game mends, and skies. */
export const onlyCard = name => [2, 5].includes(copies(name, true));

/**
 * Helpers for `program`, the promise of a WebAssembly.Module. `unpack(webp)` promises the picture, with
 * its width, its height and `copies` behind it, or null where that isn't possible: then the game does it. With
 * `copies` the smaller ones are there too: 1 for colours, 2 for other numbers, as above.
 */
export function helpers(program, many = Math.min(MOST, Math.max(1, (navigator.hardwareConcurrency ?? 2) - 1)), patience = PATIENCE) {
  const waiting = [];
  const free = [];
  // Who unpacks what now.
  const busy = new Map();
  let ended = false;
  let silence;
  /** Something was heard, or there's work again after none. */
  const heard = () => {
    clearTimeout(silence);
    silence = !ended && (busy.size || waiting.length) ? setTimeout(end, patience) : undefined;
  };
  const code = URL.createObjectURL(new Blob([`(${help})()`], { type: 'text/javascript' }));
  const all = Array.from({ length: many }, () => new Worker(code));
  // What the game's first frame needs, then the largest, or it would be the last one, and everybody waits for it.
  function next() {
    waiting.sort((a, b) => a.hasTime - b.hasTime || b.webp.length - a.webp.length);
    while (free.length && waiting.length) {
      const [worker, one] = [free.pop(), waiting.shift()];
      busy.set(worker, one);
      worker.postMessage({ webp: one.webp, copies: one.copies });
    }
  }
  /**
   * They rest. What isn't done by then is the game's to do. They aren't ended: when they were, a few
   * starts never got past the loading page (tidy-puffin-45 found it, on an M5; see docs/speed.md).
   */
  function end() {
    if (ended) return;
    ended = true;
    clearTimeout(silence);
    for (const worker of all) worker.postMessage('rest');
    for (const { done } of [...busy.values(), ...waiting.splice(0)]) done(null);
    URL.revokeObjectURL(code);
  }
  for (const worker of all) {
    worker.onmessage = ({ data }) => {
      busy.get(worker)?.done(data);
      busy.delete(worker);
      free.push(worker);
      next();
      heard();
    };
    worker.onerror = event => { event.preventDefault(); end(); };
  }
  program.then(module => {
    if (ended) return;
    for (const worker of all) worker.postMessage(module);
    free.push(...all);
    next();
  }).catch(end);
  return {
    unpack: (webp, copies = 0, hasTime = false) => new Promise(done => {
      if (ended) return done(null);
      waiting.push({ webp, copies, hasTime, done });
      next();
      if (!silence) heard();
    }),
    end,
  };
}
