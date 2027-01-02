// node web/been.test.mjs: what the map remembers of the roads.
import assert from 'node:assert/strict';
import { test } from 'node:test';

const store = new Map();
globalThis.window = {};
globalThis.localStorage = { getItem: key => store.get(key) ?? null, setItem: (key, text) => store.set(key, text) };
const { pack, unpack, wasAt, wasNear, here } = await import('./been.js');

test('the pieces come back as they were, in few letters', () => {
  const pieces = new Set([60, 3, 1, 2, 0]);
  assert.equal(pack(pieces), '0-3 60');
  assert.deepEqual([...unpack('0-3 60')], [0, 1, 2, 3, 60]);
  assert.equal(pack(new Set()), '');
});

test('what somebody else wrote there does no harm', () => {
  for (const text of [null, undefined, '', 'nonsense', '5-', '0-99999999']) assert.equal(unpack(text).size, 0, text);
});

test('where the car has been is kept, each road by itself', () => {
  window.longDetourAt(0, 120, 1, -120, 0, -1);
  window.longDetourAt(0, 155, 1, -155, 0, -1);
  window.longDetourAt(1, 20, 5, 6, 1, 0);
  assert.deepEqual([here.way, here.x, here.z, here.ahead[0]], [1, 5, 6, 1]);
  assert.ok(wasAt(0, 149) && wasAt(0, 199) && !wasAt(0, 99) && !wasAt(2, 120));
  assert.ok(wasNear(0, 220) && !wasNear(0, 260));
  assert.deepEqual(JSON.parse([...store.values()][0]), { long: '2-3', side: '0', lap: '' });
});
