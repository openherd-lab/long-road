// The map, a page of the menu: the land, the roads, what you've driven of them, and where you are. Each
// place is a button that lies over the picture, so keys, gamepad, fingers and screen readers reach it
// as they reach the rest of the menu.
import { WAYS, PIECE, here, wasAt, wasNear } from './been.js';
import { jump } from './jump.js';
import { paint, world } from './land.js';
import { make } from './parts.js';

const [LAP, SIDE] = [WAYS.indexOf('lap'), WAYS.indexOf('side')];
/** How near one can go, in pixels for a metre. */
const NEAR = 1.6;
const [DARK, DRIVEN, AHEAD] = ['#39413c', '#ffd27a', '#b3b09f'];
const far = metres => (metres < 950 ? `${Math.round(metres / 50) * 50} m` : `${(metres / 1000).toFixed(1)} km`);

export function map(page) {
  const canvas = make(page, 'canvas');
  const tip = make(page, 'p', { className: 'tip', textContent: 'Unfolding the map' });
  const layer = make(page, 'div', { className: 'places' });
  const draw = canvas.getContext('2d');
  /** What's in the middle of the picture, and pixels for a metre. The road runs to the right, and on a phone held upright it runs up. */
  const view = { x: 0, z: 0, k: 0, tall: false };
  let [data, land, places, wide, high, least] = [null, null, [], 0, 0, 0];

  const to = (x, z) => (view.tall
    ? [wide / 2 + (x - view.x) * view.k, high / 2 + (z - view.z) * view.k]
    : [wide / 2 - (z - view.z) * view.k, high / 2 + (x - view.x) * view.k]);
  /** The other way round, for a distance on the screen. */
  const by = (right, down) => (view.tall ? [right / view.k, down / view.k] : [down / view.k, -right / view.k]);

  const line = (points, width, colour, closed) => {
    draw.beginPath();
    points.forEach(([x, z], i) => draw[i ? 'lineTo' : 'moveTo'](...to(x, z)));
    if (closed) draw.closePath();
    Object.assign(draw, { lineWidth: width, strokeStyle: colour });
    draw.stroke();
  };
  /** The parts of a road that are driven, each as its points. */
  const driven = (way, points) => {
    const parts = [];
    const each = PIECE / data.step;
    for (let piece = 0, on = null; piece * each < points.length - 1; piece++) {
      if (!wasAt(way, piece * PIECE)) { on = null; continue; }
      const more = points.slice(piece * each, (piece + 1) * each + 1);
      if (on) on.push(...more.slice(1));
      else parts.push(on = more);
    }
    return parts;
  };

  function show() {
    if (!data || !wide) return;
    // The land fills the picture as far as it goes.
    const [left, top] = data.low;
    const half = view.tall ? [wide, high] : [high, wide];
    for (const [i, side] of ['x', 'z'].entries()) {
      const [all, out] = [data.size[i] * data.cell, half[i] / 2 / view.k];
      const from = data.low[i];
      view[side] = all < out * 2 ? from + all / 2 : Math.min(from + all - out, Math.max(from + out, view[side]));
    }
    const dots = canvas.width / wide;
    draw.setTransform(dots, 0, 0, dots, 0, 0);
    draw.clearRect(0, 0, wide, high);
    const [x, y] = to(left, top);
    const pixel = view.k * data.cell * (data.size[0] - 1) / land.width;
    draw.save();
    draw.transform(...(view.tall ? [pixel, 0, 0, pixel, x, y] : [0, pixel, -pixel, 0, x, y]));
    draw.drawImage(land, 0, 0);
    draw.restore();

    Object.assign(draw, { lineCap: 'round', lineJoin: 'round' });
    const { long, side, lap } = data.roads;
    const thick = Math.min(9, 3.2 + view.k * 9);
    for (const points of [long, side, lap]) line(points, thick + 3, DARK, points === lap);
    for (const [way, points] of [long, side, lap].entries()) {
      line(points, thick * (way ? 0.8 : 1), way === LAP ? '#fff' : AHEAD, way === LAP);
      for (const part of way === LAP ? [] : driven(way, points)) line(part, thick * (way === SIDE ? 0.8 : 1), DRIVEN);
    }
    for (const place of places) {
      const [px, py] = to(place.x, place.z);
      place.button.style.transform = `translate(${px}px, ${py}px)`;
      place.button.classList.toggle('over', px > wide - 190);
    }
    you();
  }

  function you() {
    const [x, y] = to(here.x, here.z);
    const [x1, y1] = to(here.x + here.ahead[0], here.z + here.ahead[1]);
    draw.save();
    draw.translate(x, y);
    draw.rotate(Math.atan2(y1 - y, x1 - x));
    draw.beginPath();
    for (const [a, b] of [[17, 0], [-11, -11], [-5, 0], [-11, 11]]) draw.lineTo(a, b);
    draw.closePath();
    Object.assign(draw, { fillStyle: '#1769c2', strokeStyle: '#fff', lineWidth: 3 });
    draw.stroke();
    draw.fill();
    draw.restore();
  }

  /** As large as the page, and turned the way it's held. */
  function fit() {
    [wide, high] = [page.clientWidth, page.clientHeight];
    if (!data || !wide) return;
    const dots = Math.min(2, devicePixelRatio);
    Object.assign(canvas, { width: wide * dots, height: high * dots });
    const tall = high > wide;
    if (!land || tall !== view.tall) land = paint(data, tall ? [0.7, 0.7] : [0.7, -0.7]);
    view.tall = tall;
    const long = data.size[1] * data.cell;
    least = Math.max(wide, high) / long;
    view.k = Math.max(view.k, least);
    show();
  }

  /** Without a finger to say where, it's round the chosen place, or you. */
  const aim = () => {
    const place = places.find(({ button }) => button === document.activeElement) ?? here;
    return to(place.x, place.z);
  };
  function zoom(times, [px, py] = aim()) {
    const k = Math.min(NEAR, Math.max(least, view.k * times));
    // What's under the finger stays there.
    const [ax, az] = by(px - wide / 2, py - high / 2);
    const share = 1 - view.k / k;
    view.x += ax * share;
    view.z += az * share;
    view.k = k;
    show();
  }

  function fill() {
    places = data.places.map(place => {
      const button = make(layer, 'button', { className: 'place' });
      button.dataset.stop = '';
      make(button, 'i');
      const words = make(button, 'span');
      const one = { ...place, way: WAYS.indexOf(place.way), button, name: make(words, 'b'), said: make(words, 'small') };
      button.addEventListener('focus', () => reach(one));
      // A first touch says what it is, and a second goes there.
      let known = true;
      button.addEventListener('pointerdown', event => { known = event.pointerType !== 'touch' || button === document.activeElement; });
      button.addEventListener('click', event => {
        if (event.detail && !known || !open(one)) return;
        jump(one.way, one.at);
        // The menu hears it, and closes.
        page.dispatchEvent(new CustomEvent('leave', { bubbles: true }));
      });
      return one;
    });
  }
  /** One can go back to what one has seen. The race track is open to everybody from the start. */
  const open = place => place.way === LAP || wasNear(place.way, place.at);
  function name() {
    for (const place of places) {
      const seen = open(place);
      place.button.classList.toggle('unseen', !seen);
      place.name.textContent = seen ? place.title : 'Not seen yet';
      place.said.textContent = `${far(Math.hypot(place.x - here.x, place.z - here.z))} from here. ${seen ? 'Go there' : 'Drive there once, and it opens'}`;
    }
  }
  /** Brings a place into the picture, if it isn't. */
  function reach(place) {
    const [px, py] = to(place.x, place.z);
    const [right, down] = [px - Math.min(wide - 200, Math.max(60, px)), py - Math.min(high - 110, Math.max(90, py))];
    if (!right && !down) return;
    const [x, z] = by(right, down);
    view.x += x;
    view.z += z;
    show();
  }

  // One finger or the mouse moves it, two fingers or the wheel zoom.
  const fingers = new Map();
  const spread = () => { const [a, b] = [...fingers.values()]; return Math.hypot(a[0] - b[0], a[1] - b[1]); };
  canvas.addEventListener('pointerdown', event => {
    canvas.setPointerCapture(event.pointerId);
    fingers.set(event.pointerId, [event.offsetX, event.offsetY]);
  });
  canvas.addEventListener('pointermove', event => {
    const before = fingers.get(event.pointerId);
    if (!before) return;
    const was = fingers.size === 2 && spread();
    const now = [event.offsetX, event.offsetY];
    fingers.set(event.pointerId, now);
    const [x, z] = by((now[0] - before[0]) / fingers.size, (now[1] - before[1]) / fingers.size);
    view.x -= x;
    view.z -= z;
    if (was) {
      const [a, b] = [...fingers.values()];
      zoom(spread() / was, [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2]);
    } else show();
  });
  for (const over of ['pointerup', 'pointercancel']) canvas.addEventListener(over, event => fingers.delete(event.pointerId));
  page.addEventListener('wheel', event => {
    event.preventDefault();
    const box = canvas.getBoundingClientRect();
    zoom(Math.exp(-event.deltaY * (event.deltaMode ? 0.05 : 0.0022)), [event.clientX - box.left, event.clientY - box.top]);
  }, { passive: false });
  const buttons = make(page, 'div', { className: 'zoom' });
  for (const [sign, words, times] of [['+', 'Nearer', 1.5], ['−', 'Further away', 1 / 1.5]]) {
    make(buttons, 'button', { textContent: sign, onclick: () => zoom(times) }).setAttribute('aria-label', words);
  }
  page.addEventListener('keydown', event => {
    if (['+', '='].includes(event.key)) zoom(1.5);
    else if (event.key === '-') zoom(1 / 1.5);
  });
  new ResizeObserver(fit).observe(page);

  const ready = world().then(all => {
    data = { ...all, places: all.places.map(({ name: title, ...place }) => ({ ...place, title })) };
    fill();
    name();
    tip.hidden = true;
    [view.x, view.z] = [here.x, here.z];
    fit();
    // Whoever waited gets the keys onto the map.
    if (!page.hidden && !layer.contains(document.activeElement)) nearest().button.focus();
  }).catch(error => {
    console.warn(error);
    tip.textContent = 'The map didn’t load. Close it and open it again.';
  });

  const nearest = () => places.reduce((best, one) => {
    const way = one => Math.hypot(one.x - here.x, one.z - here.z);
    return !best || way(one) < way(best) ? one : best;
  }, null);
  return {
    ready,
    opened: () => { if (data) { name(); [view.x, view.z] = [here.x, here.z]; fit(); } },
    first: () => nearest()?.button,
    /** From one place to the next that lies that way. */
    moves: move => {
      const way = { left: [-1, 0], right: [1, 0], up: [0, -1], down: [0, 1] }[move];
      const now = places.find(({ button }) => button === document.activeElement);
      if (!way || !places.length) return false;
      const [x, y] = now ? to(now.x, now.z) : [wide / 2, high / 2];
      let [best, least] = [null, Infinity];
      for (const place of places) {
        if (place === now) continue;
        const [px, py] = to(place.x, place.z);
        const [on, aside] = [(px - x) * way[0] + (py - y) * way[1], Math.abs((px - x) * way[1]) + Math.abs((py - y) * way[0])];
        const cost = on + aside * 2;
        if (on > 4 && aside < on * 3 && cost < least) [best, least] = [place, cost];
      }
      best?.button.focus();
      return true;
    },
  };
}
