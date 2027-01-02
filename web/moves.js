// What a player asks of a menu, whichever way: with arrow keys or a gamepad. It calls
// `on(move, code)`, where a move is 'up', 'down', 'left', 'right', 'ok', 'back', 'menu', 'settings',
// 'map' or 'go', and takes the key from the game when that answers true.

const KEYS = {
  ArrowUp: 'up', ArrowDown: 'down', ArrowLeft: 'left', ArrowRight: 'right', KeyS: 'down', KeyA: 'left', KeyD: 'right',
  Escape: 'back', KeyO: 'settings', KeyM: 'map', KeyW: 'go', Enter: 'ok', NumpadEnter: 'ok', Space: 'ok',
};
/** These may be held, to go on through a list. */
const AGAIN = ['up', 'down', 'left', 'right'];

// A gamepad as browsers lay it out: 0 is the bottom button, 1 the right one, 7 the right trigger.
// Those that may end the menu count when let go, or the game would still see them pressed.
const PRESSED = { 7: 'go', 12: 'up', 13: 'down', 14: 'left', 15: 'right' };
const RELEASED = { 0: 'ok', 1: 'back', 9: 'menu' };
/** Milliseconds until a stick that's held goes on, and from then on. */
const [FIRST, NEXT] = [380, 130];

/** Which way a stick points, if it points anywhere. */
const way = ([x = 0, y = 0]) => {
  if (Math.hypot(x, y) < 0.55) return null;
  if (Math.abs(x) > Math.abs(y)) return x < 0 ? 'left' : 'right';
  return y < 0 ? 'up' : 'down';
};

export function moves(on) {
  addEventListener('keydown', event => {
    if (event.ctrlKey || event.metaKey || event.altKey) return;
    const move = KEYS[event.code];
    if (!move || event.repeat && !AGAIN.includes(move)) return;
    if (!on(move, event.code, event.repeat)) return;
    event.preventDefault();
    event.stopPropagation();
  }, { capture: true });

  const held = new Map();
  let polling = false;
  const poll = now => {
    const all = navigator.getGamepads().filter(pad => pad?.mapping === 'standard');
    for (const pad of all) {
      const before = held.get(pad.index) ?? { down: [], points: null, next: 0 };
      const down = pad.buttons.map(({ pressed, value }) => pressed || value > 0.4);
      const points = way(pad.axes);
      const next = points !== before.points ? now + FIRST : now >= before.next ? now + NEXT : before.next;
      held.set(pad.index, { down, points, next });
      if (points && next !== before.next) on(points, 'pad', points === before.points);
      for (const [i, move] of Object.entries(PRESSED)) if (down[i] && !before.down[i]) on(move, 'pad');
      for (const [i, move] of Object.entries(RELEASED)) if (!down[i] && before.down[i]) on(move, 'pad');
    }
    polling = all.length > 0;
    if (polling) requestAnimationFrame(poll);
  };
  addEventListener('gamepadconnected', () => {
    if (!polling) requestAnimationFrame(poll);
    polling = true;
  });
}
