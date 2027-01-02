// Fetches the game and what lies beside it: the pictures and models of `game/assets`, which build.sh
// puts there, each named after what's in it. They stay in the browser's own store, so whoever comes
// back loads only what changed since. A server may tell the browser to ask again for every file after
// some minutes, and a new build online makes all of them look new: so that isn't left to it.
import { FILES, WHERE } from './beside-list.js';
import { whole } from './again.js';
import { car, hasTrack, startsAtTrack } from './quality.js';
import { later } from './later.js';
import { late } from './late.js';
import { copies, helpers, here, onlyCard } from './unpack.js';

const STORE = 'long-detour';
// None in a private window, perhaps, or when the disk is full: then it's loaded every time.
const store = await globalThis.caches?.open(STORE).catch(() => null);
/** Whether the graphics card reads pictures in blocks (BC7). `?try=unsqueezed` goes without, to compare. */
const squeezes = Boolean(window.longDetourCard?.features.has('texture-compression-bc'))
  && !(new URLSearchParams(location.search).get('try') ?? '').split(',').includes('unsqueezed');
window.longDetourSqueezes = () => squeezes;
/** `?try=nolate`: the game gets every picture itself, to compare. */
const hasLate = !(new URLSearchParams(location.search).get('try') ?? '').split(',').includes('nolate');
const place = ([file]) => new URL(file === 'game_bg.wasm' ? file : WHERE + file, import.meta.url);
// The store's name for it: the game's own file is called the same in every build.
const key = ([file, , hash]) => new URL(`/${STORE}/${hash}/${file}`, location.href).href;

// What's kept may be the very thing that came only in part: a new try goes past it, and replaces it.
async function load(what, signal, again) {
  const kept = !again && await store?.match(key(what)).catch(() => null);
  if (kept) return kept;
  const response = await fetch(place(what), { signal });
  if (response.ok) store?.put(key(what), response.clone()).catch(() => {});
  return response;
}

// Of the cars only the one you drive, and the race track's own only where there is one. Another car or place starts the page anew.
const needed = name => name.startsWith('track/') ? hasTrack : !name.startsWith('car/') || name.startsWith(`car/${car}.`) || name.startsWith(`car/${car}_`);
/** The race track's buildings are unpacked once the road is under way, unless the game begins there. Its asphalt is in the road's own pictures. */
const canWait = name => name.startsWith('track/') && !name.startsWith('track/asphalt') && !startsAtTrack;
const NEEDED = Object.fromEntries(Object.entries(FILES).filter(([name]) => needed(name)));
const TOTAL = Object.values(NEEDED).reduce((sum, [, size]) => sum + size, 0);

/** Loads everything that's needed. `progress` hears how much of it is there, from 0 to 1. Returns the game's file. */
export async function fetchGame(progress) {
  let got = 0;
  const stream = what => whole(what[0], what[1], (...how) => load(what, ...how), bytes => {
    got += bytes;
    progress(got / TOTAL);
  });
  const { 'game_bg.wasm': game, ...others } = NEEDED;
  // They stay: the game asks for them only once it has the graphics card, and may ask again.
  const there = new Map();
  // Pictures, unpacked already. Each is given once and then forgotten, as they're large.
  const pictures = new Map();
  window.longDetourAsset = name => {
    if (!there.has(name)) throw new Error(`game/assets/${name} isn't beside the game`);
    // Only its name, by which `unpack` in game/src/look/photo.rs asks for the picture.
    return pictures.has(name) ? new TextEncoder().encode(`picture:${name}`) : forCard.given(name);
  };
  window.longDetourPicture = name => {
    const picture = pictures.get(name);
    pictures.delete(name);
    return picture ?? onRoad.take(name) ?? there.get(name);
  };
  const program = WebAssembly.compileStreaming(fetch(new URL('unpack.wasm', import.meta.url)));
  const { unpack, end } = helpers(program);
  // One helper is enough while somebody drives.
  const onRoad = later(name => there.get(name), () => helpers(program, 1));
  window.longDetourReady = onRoad.ready;
  const forCard = late(name => there.get(name), here(program));
  const withoutGame = [];
  window.longDetourSize = forCard.size;
  window.longDetourExtra = forCard.extra;
  const { createTexture } = GPUDevice.prototype;
  GPUDevice.prototype.createTexture = function (what) {
    const texture = createTexture.call(this, what);
    forCard.made(this.queue, texture);
    return texture;
  };
  const body = stream(game);
  await Promise.all(Object.entries(others).map(async ([name, what]) => {
    let body = stream(what);
    if (what[0].endsWith('.gz')) body = body.pipeThrough(new DecompressionStream('gzip'));
    there.set(name, new Uint8Array(await new Response(body).arrayBuffer()));
    if (!name.endsWith('.webp') || canWait(name)) return;
    const hasTime = hasLate && onlyCard(name);
    const unpacked = unpack(there.get(name), copies(name, squeezes), hasTime);
    if (hasTime) {
      withoutGame.push(unpacked);
      forCard.add(name, copies(name, squeezes), unpacked);
      return;
    }
    const picture = await unpacked;
    if (picture) pictures.set(name, picture);
  })).catch(error => { end(); throw error; });
  Promise.all(withoutGame).then(end);
  return {
    wasm: new Response(body, { headers: { 'Content-Type': 'application/wasm' } }),
    /** Once every picture the game has made room for is on the graphics card. */
    placed: forCard.placed,
    /** Once the game has started: forgets what older builds had. */
    async tidy() {
      const now = new Set(Object.values(FILES).map(key));
      for (const old of await store?.keys() ?? []) if (!now.has(old.url)) await store.delete(old);
    },
  };
}
