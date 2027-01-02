// node web/unpack.test.mjs: who unpacks which picture, without a browser.
import assert from 'node:assert/strict';
import { test } from 'node:test';

const made = [];
/** Does a picture when told to. */
globalThis.Worker = class {
  constructor() { made.push(this); this.got = []; }
  postMessage(what) { this.got.push(what); }
  get gone() { return this.got.at(-1) === 'rest'; }
};
URL.createObjectURL = () => 'blob:';
URL.revokeObjectURL = () => {};
const { copies, helpers } = await import('./unpack.js');
const soon = () => new Promise(done => setImmediate(done));
const file = size => new Uint8Array(size);

test('the largest picture goes first, and each helper gets the next when it is done', async () => {
  made.length = 0;
  const { unpack, end } = helpers(Promise.resolve('program'), 1);
  const [small, large] = [unpack(file(1)), unpack(file(9))];
  await soon();
  const [one] = made;
  assert.deepEqual(one.got.map(x => x.webp?.length ?? x.length), ['program'.length, 9]);
  one.onmessage({ data: 'the large one' });
  assert.equal(await large, 'the large one');
  assert.equal(one.got.at(-1).webp.length, 1);
  one.onmessage({ data: 'the small one' });
  assert.equal(await small, 'the small one');
  end();
  assert.ok(one.gone);
  assert.equal(await unpack(file(1)), null);
});

test('without the program, or when a helper breaks, the game does it', async () => {
  const lost = helpers(Promise.reject(new Error('404')), 2);
  assert.equal(await lost.unpack(file(3)), null);
  made.length = 0;
  const { unpack } = helpers(Promise.resolve('program'), 1);
  const both = [unpack(file(2)), unpack(file(1))];
  await soon();
  made[0].onerror({ preventDefault() {} });
  assert.deepEqual(await Promise.all(both), [null, null]);
});

test('nobody waits for ever for a program that never comes, or a helper that says nothing', async () => {
  const never = helpers(new Promise(() => {}), 1, 20);
  assert.deepEqual(await Promise.all([never.unpack(file(1)), never.unpack(file(2))]), [null, null]);
  made.length = 0;
  const { unpack } = helpers(Promise.resolve('program'), 1, 50);
  const both = [unpack(file(2)), unpack(file(1))];
  await new Promise(done => setTimeout(done, 30));
  made[0].onmessage({ data: 'the large one' });
  // Each word gives the others as long again.
  await new Promise(done => setTimeout(done, 30));
  assert.ok(!made[0].gone);
  assert.deepEqual(await Promise.all(both), ['the large one', null]);
  assert.ok(made[0].gone);
});

test('having no work is no silence', async () => {
  made.length = 0;
  const { unpack } = helpers(Promise.resolve('program'), 1, 20);
  const one = unpack(file(1));
  await soon();
  made[0].onmessage({ data: 'it' });
  await one;
  await new Promise(done => setTimeout(done, 50));
  assert.ok(!made[0].gone);
});

test('which smaller copies a picture needs is in its name', () => {
  for (const name of ['plants/birch.webp', 'car/howl.webp', 'ground/asphalt_worn.webp', 'plants/young-far.webp', 'verge/lupin.webp']) assert.equal(copies(name), 1, name);
  for (const name of ['ground/rock_n.webp', 'plants/birch-n.webp', 'car/howl_orm.webp', 'plants/fir2-deep.webp']) assert.equal(copies(name), 2, name);
  for (const name of ['sky.webp', 'grey_sky.webp']) assert.equal(copies(name), 0, name);
  for (const name of ['car/howl.webp', 'ground/rock.webp', 'plants/birch-bark.webp', 'plants/fir-far.webp', 'scans/rock_09.webp']) assert.equal(copies(name, true), 5, name);
  for (const name of ['plants/birch.webp', 'plants/scrub.webp', 'verge/lupin.webp', 'scans/fern_02.webp']) assert.equal(copies(name, true), 1, name);
  assert.equal(copies('ground/rock_n.webp', true), 2);
});

test('what the first frame needs goes before what has time', async () => {
  made.length = 0;
  const { unpack, end } = helpers(Promise.resolve('program'), 1);
  unpack(file(9), 2, true);
  unpack(file(1), 1);
  await soon();
  assert.equal(made[0].got.at(-1).webp.length, 1);
  end();
});
