// node web/lost.test.mjs: what the page does when the graphics card is lost, without a browser.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { lately, whenLost } from './lost.js';

const soon = () => new Promise(done => setImmediate(done));
console.error = () => {};
/** A card whose devices are lost when told to. */
function cards() {
  const lose = [];
  class Adapter {
    async requestDevice(what) { return { what, lost: new Promise(done => lose.push(done)) }; }
  }
  return { lose, Adapter };
}

test('a lost card is told once, and the game gets its device as ever', async () => {
  const { lose, Adapter } = cards();
  let told = 0;
  whenLost(() => { told += 1; }, Adapter);
  const device = await new Adapter().requestDevice('as asked');
  await new Adapter().requestDevice();
  assert.equal(device.what, 'as asked');
  await soon();
  assert.equal(told, 0);
  lose[0]({ reason: 'unknown', message: 'gone' });
  lose[1]({ reason: 'unknown', message: 'gone' });
  await soon();
  assert.equal(told, 1);
});

test('nothing is said of a card the page let go itself', async () => {
  const { lose, Adapter } = cards();
  let told = 0;
  whenLost(() => { told += 1; }, Adapter);
  await new Adapter().requestDevice();
  lose[0]({ reason: 'destroyed', message: '' });
  await soon();
  assert.equal(told, 0);
});

test('a card that is refused is told too, and the game still hears of it', async () => {
  let told = 0;
  class Adapter { async requestDevice() { throw new Error('no longer there'); } }
  whenLost(() => { told += 1; }, Adapter);
  await assert.rejects(new Adapter().requestDevice(), /no longer there/);
  assert.equal(told, 1);
});

test('the page knows for some minutes that the card was lost', async () => {
  const kept = new Map();
  globalThis.sessionStorage = { getItem: key => kept.get(key) ?? null, setItem: (key, value) => kept.set(key, String(value)) };
  assert.equal(lately(), false);
  const { lose, Adapter } = cards();
  whenLost(() => {}, Adapter);
  await new Adapter().requestDevice();
  lose[0]({ reason: 'unknown', message: 'gone' });
  await soon();
  assert.equal(lately(), true);
  assert.equal(lately(Date.now() + 200_000), false);
});
