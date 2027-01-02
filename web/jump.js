// From the map to another place. The picture goes dark, the game puts the car there, and when it has
// drawn the new place the picture comes back.

import { WAYS } from './been.js';

/** As in game/src/jump.rs: the road and the metres along it, in one number. */
const APART = 1e6;
/** Seconds in which it goes dark, and frames the new place has before it shows. */
const [FADES, FRAMES] = [0.2, 3];
/** Milliseconds it waits at most for what the new place still loads. */
const PATIENCE = 8000;
/** And for the shaders of what's drawn there: after that it shows without them, as they come. */
const SHADERS = 3000;

let [wanted, left, dark, latest, drawn] = [-1, 0, null, 0, 0];

export function jump(way, along) {
  if (!dark) {
    dark = document.body.appendChild(document.createElement('div'));
    dark.id = 'dark';
    dark.style.transition = `opacity ${FADES}s`;
    // Or it would be dark at once.
    dark.getBoundingClientRect();
  }
  dark.classList.add('there');
  setTimeout(() => { wanted = way * APART + along; }, FADES * 1000);
}

// `?jump=lap,2300` goes there by itself once the game runs, for pictures and measuring.
const [to, metres] = (new URLSearchParams(globalThis.location?.search).get('jump') ?? '').split(',');
let waits = WAYS.includes(to) ? 60 : 0;

/** The game asks in every frame, and says whether the new place is still `loading`. Below nothing is nowhere. */
window.longDetourJump = loading => {
  if (waits > 0 && --waits === 0) jump(WAYS.indexOf(to), Number(metres) || 0);
  const time = performance.now();
  const holds = (loading && time < latest) || time < drawn;
  if (left > 0 && !holds && --left === 0) dark.classList.remove('there');
  const now = wanted;
  if (now >= 0) {
    [wanted, left, latest] = [-1, FRAMES, time + PATIENCE];
    // Without pipelines.js there's nothing to wait for.
    const all = window.longDetourAllAtOnce?.();
    if (all) {
      const mine = drawn = time + SHADERS;
      all.then(() => { if (drawn === mine) drawn = 0; });
    }
  }
  return now;
};
