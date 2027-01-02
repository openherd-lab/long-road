// Where the car is, as the game says in every frame, and which parts of the roads the player has driven.
// That's kept in their own browser, and nothing leaves it.

/** As in `road::Way`. */
export const WAYS = ['long', 'side', 'lap'];
/** So many metres of a road are one piece: driven or not. */
export const PIECE = 50;
const KEPT = 'long-detour been';

/** The pieces in few letters: `0-54 60` are 0 to 54, and 60. */
export const pack = pieces => {
  const parts = [];
  for (const piece of [...pieces].sort((a, b) => a - b)) {
    const last = parts.at(-1);
    if (last?.[1] === piece - 1) last[1] = piece;
    else parts.push([piece, piece]);
  }
  return parts.map(([from, to]) => (from === to ? `${from}` : `${from}-${to}`)).join(' ');
};
export const unpack = text => {
  const pieces = new Set();
  for (const part of (text ?? '').split(' ').filter(Boolean)) {
    const [from, to = from] = part.split('-').map(Number);
    if (Number.isInteger(from) && Number.isInteger(to) && to - from < 10_000) for (let i = from; i <= to; i++) pieces.add(i);
  }
  return pieces;
};

// A browser may refuse, in a private window or when it's full. Then it lasts until the page closes.
const kept = (() => { try { return JSON.parse(localStorage.getItem(KEPT)) ?? {}; } catch { return {}; } })();
const been = WAYS.map(way => unpack(kept[way]));

export const here = { way: 0, along: 0, x: 0, z: 0, ahead: [0, -1] };
let last = -1;
window.longDetourAt = (way, along, x, z, fx, fz) => {
  Object.assign(here, { way, along, x, z });
  [here.ahead[0], here.ahead[1]] = [fx, fz];
  const piece = Math.floor(along / PIECE);
  const now = way * 100_000 + piece;
  if (now === last || piece < 0) return;
  last = now;
  if (been[way].has(piece)) return;
  been[way].add(piece);
  try { localStorage.setItem(KEPT, JSON.stringify(Object.fromEntries(WAYS.map((name, i) => [name, pack(been[i])])))); } catch { /* It isn't worth a word. */ }
};

/** Whether somebody has driven there, so many metres along that road. */
export const wasAt = (way, along) => been[way].has(Math.floor(along / PIECE));
/** The same for a place beside it: the piece it's at, or the next to either side. */
export const wasNear = (way, along) => [-PIECE, 0, PIECE].some(by => wasAt(way, along + by));
