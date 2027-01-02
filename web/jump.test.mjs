// node web/jump.test.mjs: a wish from the map reaches the game once, in the dark.
import assert from 'node:assert/strict';
import { test } from 'node:test';

const shown = new Set();
globalThis.window = {};
globalThis.document = {
  createElement: () => ({ style: {}, getBoundingClientRect() {}, classList: { add: name => shown.add(name), remove: name => shown.delete(name) } }),
  body: { appendChild: one => one },
};
const { jump } = await import('./jump.js');
const asks = loading => window.longDetourJump(loading);

test('the game hears of it once it is dark, and only once', async () => {
  assert.ok(asks() < 0);
  jump(2, 2300);
  assert.ok(shown.has('there') && asks() < 0, 'dark first');
  let heard = -1;
  for (let i = 0; heard < 0 && i < 500; i++) {
    await new Promise(done => setTimeout(done, 10));
    heard = asks();
  }
  assert.equal(heard, 2_002_300);
  assert.ok(shown.has('there'), 'the new place is still being drawn');
  for (let i = 0; i < 9; i++) asks(true);
  assert.ok(shown.has('there'), 'dark while it loads');
  for (let i = 0; i < 3; i++) assert.ok(asks() < 0);
  assert.ok(!shown.has('there'), 'light again');
});

const soon = () => new Promise(done => setImmediate(done));
/** Jumps, and waits until the game hears of it. */
async function there(way, along) {
  jump(way, along);
  for (let i = 0; i < 500; i++) {
    await new Promise(done => setTimeout(done, 10));
    if (asks() >= 0) return;
  }
  assert.fail('the game never heard of it');
}

test('it stays dark until the shaders of the new place are there', async () => {
  const given = [];
  window.longDetourAllAtOnce = () => new Promise(done => given.push(done));
  await there(1, 1800);
  for (let i = 0; i < 9; i++) asks();
  assert.ok(shown.has('there'), 'dark without them');
  await soon();
  given.shift()();
  await soon();
  for (let i = 0; i < 3; i++) asks();
  assert.ok(!shown.has('there'), 'light with them');
});

test('and until those are there that are made from its photographs', async () => {
  const given = [];
  window.longDetourAllAtOnce = () => new Promise(done => given.push(done));
  await there(2, 100);
  await soon();
  for (let i = 0; i < 5; i++) asks(true);
  // The first wait is over long before the last photograph has come.
  given.shift()();
  await soon();
  for (let i = 0; i < 9; i++) asks(true);
  assert.ok(shown.has('there'), 'dark while it loads');
  for (let i = 0; i < 9; i++) asks();
  await soon();
  assert.ok(shown.has('there') && given.length === 1, 'dark again for the new ones');
  given.shift()();
  await soon();
  for (let i = 0; i < 3; i++) asks();
  assert.ok(!shown.has('there'), 'light with them');
});
