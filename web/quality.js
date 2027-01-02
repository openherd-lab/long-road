// Which graphics setting the game has: `?quality=high` in the address, or else what was chosen here
// the last time, or else normal. Where normal is too much for the computer, `pace.js` notices, and
// somebody who hasn't chosen gets low. What each has is in game/src/quality.rs.

import { NAMES } from './names.js';

export { NAMES };
const KEPT = 'long-detour quality';
// When normal was too much here. After a week it's tried again: browsers and computers change.
const SLOW = 'long-detour too slow';
const WEEK = 7 * 24 * 3600 * 1000;

const kept = key => { try { return localStorage.getItem(key); } catch { return null; } };
const keep = (key, value) => { try { localStorage.setItem(key, value); } catch { /* Not the next time, then. */ } };
const known = name => (NAMES.includes(name) ? name : null);
const asked = new URLSearchParams(location.search);
const chosen = known(asked.get('quality')) ?? known(kept(KEPT));
// A measurement keeps the setting it began with.
let open = !chosen && !['auto', 'bench', 'smooth'].some(word => asked.has(word));
const slow = open && Date.now() - Number(kept(SLOW)) < WEEK;
let now = chosen ?? (slow ? 'low' : 'normal');

// Your car: `?car=concept` in the address, or the one taken in the menu the last time. Their order is that of `Which` in game/src/car_body/model.rs.
const CARS = ['ours', 'concept', 'ironvale', 'howl', 'racer'];
const TAKEN = 'long-detour car';
/** Whether the race track is played, and not the long road. */
export const onTrack = asked.get('place') === 'track';
// Until it's so for everybody, `?try=world` has the track at the end of a side road of the long one.
/** The long road, the side road and the race track, all in one land. */
export const oneWorld = (asked.get('try') ?? '').split(',').includes('world');
export const hasTrack = onTrack || oneWorld;
/** Whether its buildings are there from the first picture on, as at the end of the side road too. */
export const startsAtTrack = ['track', 'side'].includes(asked.get('place'));
// Everybody starts with the pickup, and on the race track with the race car. What's taken in one place stays there.
const [first, taken] = onTrack ? ['racer', `${TAKEN} on the track`] : ['howl', TAKEN];
export const car = [asked.get('car'), kept(taken)].find(name => CARS.includes(name)) ?? first;
export const keepCar = name => keep(taken, name);
window.longDetourCar = () => CARS.indexOf(car);

// The game asks in every frame, so a change shows at once.
window.longDetourQuality = () => NAMES.indexOf(now);

export const quality = () => now;

/** Whether the game went to low by itself. */
export const byItself = () => open && now === 'low';

function change(name) {
  now = name;
  dispatchEvent(new Event('long-detour-quality'));
}

/** Whether `lower` would change anything. */
export const canLower = () => open && now !== 'low';

/** Goes to low, unless somebody has chosen. */
export function lower() {
  if (!open || now === 'low') return;
  keep(SLOW, Date.now());
  change('low');
}

/** Changes it, and keeps it for the next time. */
export function choose(name) {
  if (!known(name)) throw new Error(`No such setting: ${name}`);
  open = false;
  change(name);
  keep(KEPT, name);
}
