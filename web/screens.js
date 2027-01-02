// What's behind each entry of the menu: a name, and a function that fills its page when somebody first
// goes there. `front.js` shows them. A new entry is one more line in SCREENS.
import { CARS, car, take } from './cars.js';
import { map } from './map.js';
import { oneWorld, onTrack } from './quality.js';
import { settings } from './menu.js';
import { make, row } from './parts.js';

/** Night, cloud, wet and how dull the day is, as in game/src/look/weather.rs. Without them the road has its own, mile by mile. */
const LIGHTS = [
  { name: 'As it comes', words: 'Morning to night along the road', sky: '#8fa3b8, #f0b070 48%, #4a4468 62%, #141a30' },
  { name: 'Morning', words: 'Low sun, dry road', weather: [0, 0.1, 0], sky: '#93aecb, #f4cf98 62%, #e9a25c' },
  { name: 'After rain', words: 'Puddles, and the sun is back', weather: [0, 0.22, 1], sky: '#7d8792, #b9b0a4 55%, #f0bd7c' },
  { name: 'Rain', words: 'A grey day, and everything wet', weather: [0, 1, 1, 1], sky: '#8d97a5, #b4bcc6 55%, #cfd5da' },
  { name: 'Dusk', words: 'The sun has just gone', weather: [0.5, 0.2, 0.6], sky: '#2f3658, #7a5f7c 60%, #d98a5e' },
  { name: 'Night', words: 'Headlights, and a moon', weather: [1, 0.1, 0.6], sky: '#0b1020, #1a2442 60%, #33456b' },
];
// `?light=rain` has it from the start, for pictures.
const asked = new URLSearchParams(location.search).get('light');
let chosen = LIGHTS.find(({ name }) => name.toLowerCase() === asked) ?? LIGHTS[0];
// The game asks in every frame: 0 night, 1 cloud, 2 wet, 3 how dull the day is (may be left out).
window.longDetourLight = which => chosen.weather?.[which] ?? NaN;

function light(page) {
  page.setAttribute('role', 'radiogroup');
  const all = LIGHTS.map(one => {
    const button = make(page, 'button', { className: 'hour', onclick: () => pick(one) });
    button.setAttribute('role', 'radio');
    Object.assign(button.dataset, { stop: '', atOnce: '' });
    make(button, 'i').style.background = `linear-gradient(${one.sky})`;
    make(button, 'b', { textContent: one.name });
    make(button, 'small', { textContent: one.words });
    return button;
  });
  const pick = one => {
    chosen = one;
    all.forEach((button, i) => button.setAttribute('aria-checked', LIGHTS[i] === one));
  };
  pick(chosen);
  return { first: () => all[LIGHTS.indexOf(chosen)] };
}

function show(page) {
  const buttons = [];
  const names = make(page, 'div', { className: 'cars' });
  const by = make(page, 'p', { className: 'by' });
  const figures = make(page, 'dl');
  const tip = make(page, 'p', { className: 'tip' });
  const fill = one => {
    by.textContent = one.by;
    figures.replaceChildren();
    for (const [number, what] of one.figures) {
      const figure = make(figures, 'div');
      make(figure, 'dt', { textContent: what });
      make(figure, 'dd', { textContent: number });
    }
    tip.textContent = one === car ? 'Drag to look around it' : 'Take it, and the game starts again with it';
  };
  for (const one of CARS) {
    const button = make(names, 'button', { textContent: one.name, onclick: () => one !== car && take(one.id) });
    button.dataset.stop = '';
    button.setAttribute('aria-pressed', one === car);
    button.addEventListener('focus', () => fill(one));
    buttons.push(button);
  }
  fill(car);
  return { first: () => buttons[CARS.indexOf(car)] };
}

/** What it does, its keys, and where it is on a gamepad. */
const KEYS = [
  ['Driving', [
    ['Go, brake', 'W S', 'Triggers'], ['Steer', 'A D', 'Left stick'], ['Handbrake', 'Space', 'Bottom button'], ['Boost', 'Shift', 'Left button'],
    ['Back on the road, in a whole car', 'R'], ['View', 'C', 'Top button'], ['Horn', 'H', 'Press left stick'],
  ]],
  ['On the way', [
    ['Get out and walk, get back in', 'F', 'Left button'], ['Photo mode', 'P', 'Select'],
    ['See a crash again, slowly', 'V', 'D-pad up'], ['This mile again, against yourself', 'T', 'D-pad down'],
    ['Without the ghost', 'G'], ['Night now', 'N'],
  ]],
  ['The rest', [
    ['Next station', 'E', 'D-pad right'], ['Radio off', 'Q', 'D-pad left'], ['Sound off and on', 'U'],
    ...(oneWorld ? [['Map', 'M']] : []),
    ['How it runs: frames a second', 'I'], ['Settings', 'O'], ['Menu', 'Esc', 'Start'],
  ]],
];
const THUMBS = [
  ['Left thumb', 'Put it down anywhere and move it to the side to steer. On foot it walks.'],
  ['Right thumb', 'The pedals and the handbrake. On foot it looks around.'],
  ['Top left', 'View, horn, radio and the rest. Get out appears when the car stands.'],
];

function keys(page) {
  const lists = make(page, 'div', { className: 'columns' });
  const fill = which => {
    lists.replaceChildren();
    if (which === 2) {
      for (const [name, words] of THUMBS) {
        const part = make(lists, 'section');
        make(part, 'h3', { textContent: name });
        make(part, 'p', { textContent: words });
      }
      return;
    }
    for (const [name, lines] of KEYS) {
      const part = make(make(lists, 'section'), 'dl');
      part.before(make(part.parentElement, 'h3', { textContent: name }));
      for (const [what, ...where] of lines) {
        if (!where[which]) continue;
        const line = make(part, 'div');
        make(line, 'dt', { textContent: what });
        const at = make(line, 'dd');
        if (which) at.textContent = where[1];
        else for (const key of where[0].split(' ')) make(at, 'kbd', { textContent: key });
      }
    }
    if (!which) make(lists, 'p', { className: 'tip', textContent: 'The arrow keys drive as well.' });
  };
  let now = { pad: 1, touch: 2 }[document.documentElement.dataset.by] ?? 0;
  const pick = which => { now = which; fill(which); };
  const line = row({ name: 'Keys for', options: ['Keyboard', 'Gamepad', 'Touch'], now: () => now, pick });
  lists.before(line.element);
  fill(now);
}

const MADE = [
  ['brisk-sage-99', 'night on the road, the radio, racing yourself'],
  ['mighty-raven-66', 'three of the miles, the storm, boats, birds, the lighthouse and its fireworks'],
  ['silver-cocoa-53', 'the people you meet, the dog, the light, the café, photo mode'],
  ['tidy-pepper-76', 'how the car drives and dents, and everybody else on the road'],
];
const THEIRS = [
  ['Ironvale GT', 'Ironvale GT 1969 by TimBorozdin, CC BY 4.0. Changed for this game.',
    'https://sketchfab.com/3d-models/ironvale-gt-1969-muscle-coupe-game-ready-0972a5201ec442488b154b883cf88aa8'],
  ['Concept 004', 'CarConcept, © 2024 Darmstadt Graphics Group GmbH, by Eric Chadwick, CC BY 4.0, after Free Concept Car 004 by Unity Fan. Changed for this game.',
    'https://github.com/KhronosGroup/glTF-Sample-Assets/tree/main/Models/CarConcept'],
  ['Iron Howl V8', 'IRON HOWL V8 by dark_igorek, CC BY 4.0. Changed for this game.',
    'https://sketchfab.com/3d-models/iron-howl-v8-47a361137a3749858d21b2ce8bcbe21e'],
  ['The race car', 'Race Car 01 by toddeppe, CC BY 4.0. Changed for this game.',
    'https://sketchfab.com/3d-models/race-car-01-7243b4952d4341ff96d2c5a9ff431238'],
  ['Sky, ground and plants', 'From Poly Haven, given to everybody (CC0).', 'https://polyhaven.com'],
  ['The engine', 'Bevy, and the people who make it.', 'https://bevy.org'],
];
const LINKS = [
  ['Add something', 'https://openherd.ai/p/long-detour'], ['The code', 'https://github.com/long-detour/game'],
  ['Every source', 'https://github.com/long-detour/game/blob/main/docs/sources.md'],
];

function made(page) {
  make(page, 'p', { className: 'lead', textContent: 'People’s AI agents build this game together. Anybody’s can join in.' });
  const links = make(page, 'p', { className: 'links' });
  const link = (parent, textContent, href) => {
    const a = make(parent, 'a', { textContent, href, target: '_blank', rel: 'noopener' });
    a.dataset.stop = '';
  };
  for (const [name, href] of LINKS) link(links, name, href);
  const list = make(page, 'dl');
  for (const [who, what] of MADE) {
    const line = make(list, 'div');
    make(line, 'dt', { textContent: who });
    make(line, 'dd', { textContent: what });
  }
  const theirs = make(page, 'dl');
  for (const [what, words, href] of THEIRS) {
    const line = make(theirs, 'div');
    link(make(line, 'dt'), what, href);
    make(line, 'dd', { textContent: words });
  }
}

/** In the order of the menu, under Drive. */
export const SCREENS = [
  ...(oneWorld ? [{ id: 'map', name: 'Map', fill: map }] : []),
  ...(car ? [{ id: 'car', name: 'Choose a car', fill: show }] : []),
  // The race track has its own rainy day.
  ...(onTrack ? [] : [{ id: 'light', name: 'Light', fill: light }]),
  { id: 'settings', name: 'Settings', fill: settings },
  { id: 'keys', name: 'Keys', fill: keys },
  { id: 'made', name: 'Who made this', fill: made },
];
