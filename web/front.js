// The title screen, and the same menu on the way: Esc, Start on a gamepad, Menu with thumbs. It's all
// page, over the game's own picture. The game asks in every frame where the player is
// (game/src/front.rs): in the title the car waits and the camera glides round it, and on the way
// everything stands still. What's behind each entry is in `screens.js`.
import { cameBack, elsewhere, goThere } from './cars.js';
import { moves } from './moves.js';
import { make } from './parts.js';
import { oneWorld } from './quality.js';
import { SCREENS } from './screens.js';
import { afoot, key, photographs } from './touch.js';

const asked = new URLSearchParams(location.search);
/** Whoever asks for a place or a measurement is on the road at once. */
const MEASURED = ['at', 'auto', 'bench', 'smooth', 'crash', 'yardstick'].some(word => asked.has(word));
const AT_ONCE = MEASURED || asked.has('place');
const STATES = ['driving', 'title', 'stopped'];
let state = AT_ONCE ? 'driving' : 'title';
window.longDetourFront = () => STATES.indexOf(state);

const html = document.documentElement;
const canvas = document.getElementById('game');
const style = make(document.head, 'link', { rel: 'stylesheet', href: new URL('./front.css', import.meta.url).href });
await new Promise(done => { style.onload = style.onerror = done; });

// What's in the player's hand decides which hints there are: the last thing they used.
html.dataset.by = matchMedia('(pointer: coarse)').matches ? 'touch' : 'keys';
addEventListener('pointerdown', event => { html.dataset.by = event.pointerType === 'mouse' ? 'mouse' : 'touch'; }, true);

const front = make(document.body, 'div', { id: 'front', inert: true });
make(front, 'div', { className: 'shade' });
const KEYED = '<span class="by-keys"><kbd>↑</kbd><kbd>↓</kbd>Choose<kbd>Enter</kbd>Select</span>'
  + '<span class="by-pad"><i class="pad down"></i>Select</span>';
const pages = new Map();
const page = (id, name) => {
  const element = make(front, id ? 'section' : 'nav', { className: `page ${id || 'list'}`, hidden: true });
  element.setAttribute('aria-label', name);
  pages.set(id, { element, name });
  return element;
};

const list = page('', 'Menu');
const entry = (name, onclick) => {
  const button = make(list, 'button', { textContent: name, onclick });
  button.dataset.stop = '';
  return button;
};
const go = entry('Drive', () => drive());
const other = entry(elsewhere(), () => { goThere(); drive(); });
other.hidden = !oneWorld;
const entries = new Map(SCREENS.map(({ id, name }) => [id, entry(name, () => show(id))]));
for (const { id, name } of SCREENS) make(page(id, name), 'h2', { textContent: name });
const foot = make(front, 'footer');
make(foot, 'button', { className: 'back', innerHTML: '<kbd class="by-keys">Esc</kbd><i class="pad right by-pad"></i>Back', onclick: () => back() });
make(foot, 'p', { className: 'how', innerHTML: KEYED });

const hint = make(document.body, 'div', { id: 'hint' });
const corner = make(document.body, 'button', { id: 'corner', innerHTML: 'Menu<kbd>Esc</kbd>', tabIndex: -1, onclick: () => stop() });

/** The page that shows; '' is the list of entries. */
let open = '';
/** Whether it was gone to straight from the road, so that Esc leads back there. */
let direct = false;
/** Nobody has moved through the list yet: then the up arrow drives off, as it does on the road. */
let fresh = true;

const stops = () => [...pages.get(open).element.querySelectorAll('[data-stop]')].filter(stop => stop.checkVisibility());
/** The one with the keys is marked, also while the browser's own bar has them. */
const mark = stop => {
  front.querySelector('.now')?.classList.remove('now');
  stop.classList.add('now');
};
const focus = stop => {
  if (!stop) return;
  mark(stop);
  stop.focus();
};

function show(id, from = open) {
  const { fill } = SCREENS.find(screen => screen.id === id) ?? {};
  const next = pages.get(id);
  if (fill && !next.does) next.does = fill(next.element) ?? {};
  for (const [other, { element }] of pages) element.hidden = other !== id;
  open = id;
  other.textContent = elsewhere();
  front.dataset.page = id || 'list';
  fresh = true;
  next.element.scrollTop = 0;
  next.does?.opened?.();
  focus(id ? next.does.first?.() || stops()[0] : entries.get(from) ?? go);
  // Nothing to choose on it: then the keys go to the way back.
  if (!front.contains(document.activeElement)) focus(foot.firstChild);
}

const arrive = now => {
  state = now;
  html.dataset.front = now;
  front.inert = now === 'driving';
};

/** Out of the menu. `code` is a key that's already down, and the game should know of it. */
function drive(code) {
  const first = state === 'title';
  arrive('driving');
  canvas.focus();
  if (code) key('keydown', code);
  if (first) say();
}

/** Into the menu, on the way. */
function stop(id = '') {
  if (state !== 'driving' || !document.getElementById('loading').classList.contains('done')) return;
  document.exitPointerLock?.();
  hint.classList.remove('there');
  corner.classList.remove('near');
  go.textContent = 'Drive on';
  direct = !!id;
  arrive('stopped');
  show(id, '');
}

function back() {
  if (open && !direct) show('');
  else if (state === 'stopped') drive();
}

/** One small line for the first seconds, and then the picture is all there is. */
function say() {
  const thumbs = window.longDetourThumbs();
  // Held upright a phone says already that it wants to be turned.
  if (thumbs && innerWidth < innerHeight) return;
  hint.innerHTML = thumbs ? 'Left thumb steers, right thumb drives'
    : html.dataset.by === 'pad' ? '<kbd>Start</kbd><span>Menu</span>' : '<kbd>Esc</kbd><span>Menu</span>';
  hint.classList.add('there');
  setTimeout(() => hint.classList.remove('there'), 6000);
}

function step(by, held) {
  const all = stops();
  const at = all.indexOf(document.activeElement);
  const next = all[at < 0 ? 0 : at + by] ?? (held ? null : all.at(by > 0 ? 0 : -1));
  if (!next || next === document.activeElement) {
    pages.get(open).element.scrollBy({ top: by * 120, behavior: 'smooth' });
    return;
  }
  focus(next);
  if ('atOnce' in next.dataset) next.click();
}

/** On the road only the menu's own keys are taken from the game. */
function onTheRoad(move, code) {
  if (move !== 'menu' && (code === 'pad' || !['back', 'settings', 'map'].includes(move))) return false;
  const straight = pages.has(move);
  if (photographs() && !straight) ['keydown', 'keyup'].forEach(type => key(type, 'KeyP'));
  else stop(straight ? move : '');
  return true;
}

moves((move, code, held) => {
  // Where there's no map, its key is the game's.
  if (!html.dataset.front || move === 'map' && !pages.has('map')) return false;
  html.dataset.by = code === 'pad' ? 'pad' : 'keys';
  if (state === 'driving') return onTheRoad(move, code);
  const now = document.activeElement;
  const drives = !open && (move === 'go' || move === 'menu' || code === 'ArrowUp' && fresh && now === go && !held);
  if (drives) drive(code === 'pad' ? null : code);
  else if (move === 'back' || move === 'menu') back();
  else if (move === 'settings' || move === 'map') open === move ? back() : show(move);
  else if (move === 'ok') {
    // A button or a link does this by itself when a key is pressed on it.
    if (code !== 'pad' && now?.matches('button, a')) return false;
    now?.ok ? now.ok() : front.contains(now) ? now.click() : focus(stops()[0]);
  } else if (pages.get(open).does?.moves?.(move)) {
    // The page knows better what lies that way.
  } else if (move === 'left' || move === 'right') {
    const by = move === 'left' ? -1 : 1;
    if (now?.change) now.change(by);
    else if (open === 'car' && stops().length < 2) turned += by * 0.35;
    else step(by, held);
  } else {
    fresh = false;
    step(move === 'down' ? 1 : -1, held);
  }
  return true;
});

// The car can be turned with the mouse or a finger while its page is open.
let turned = 0;
window.longDetourShows = () => open === 'car' && state !== 'driving';
window.longDetourTurned = () => {
  const now = turned;
  turned = 0;
  return now;
};
const calm = matchMedia('(prefers-reduced-motion: reduce)');
window.longDetourCalm = () => calm.matches;

front.addEventListener('leave', () => drive());
front.addEventListener('focusin', event => mark(event.target));
front.addEventListener('pointerdown', event => {
  if (event.target.closest('[data-stop], .back')) return;
  // Beside everything the keys stay where they are.
  event.preventDefault();
  if (open === 'car') front.setPointerCapture(event.pointerId);
});
front.addEventListener('mousedown', event => { if (!event.target.closest('[data-stop], .back')) event.preventDefault(); });
front.addEventListener('pointermove', event => {
  if (front.hasPointerCapture(event.pointerId)) turned -= event.movementX * 0.007;
  else if (event.pointerType === 'mouse' && (event.movementX || event.movementY)) {
    html.dataset.by = 'mouse';
    const stop = event.target.closest('[data-stop], .back');
    if (stop && stop !== document.activeElement) stop.focus({ preventScroll: true });
  }
});

// While a mouse moves on the road, a button shows in the corner.
let hide = 0;
addEventListener('pointermove', event => {
  if (event.pointerType !== 'mouse' || document.pointerLockElement || state !== 'driving') return;
  corner.classList.add('near');
  clearTimeout(hide);
  hide = setTimeout(() => corner.classList.remove('near'), 2500);
});
// On foot the mouse is caught, and the browser keeps the Esc that frees it to itself. The game frees it
// too, when you get in, and for a moment at each click.
document.addEventListener('pointerlockchange', () => {
  if (document.pointerLockElement) return;
  setTimeout(() => {
    if (state === 'driving' && afoot() && !photographs() && !document.pointerLockElement) stop();
  }, 200);
});
// Whoever looks at another page comes back to where they were.
document.addEventListener('visibilitychange', () => { if (document.hidden && !MEASURED) stop(); });

/** The game is up: into the title, or onto the road. */
export function ready() {
  arrive(state);
  const first = asked.get('menu') ?? cameBack();
  if (state === 'driving') {
    canvas.focus();
    // A page of the menu at some place on the way, such as `?at=2800&menu=map`: once the loading page is gone.
    const soon = entries.has(asked.get('menu')) && setInterval(() => {
      stop(asked.get('menu'));
      if (state !== 'driving') clearInterval(soon);
    }, 200);
    return;
  }
  show(entries.has(first) ? first : '');
}
