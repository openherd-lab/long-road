// Plays somebody's first minutes on made-up laptops, with the page's own `quality.js` and `pace.js`:
// `node web/quality.test.mjs`. Who can't keep up in normal gets low, and who has chosen keeps it.
import assert from 'node:assert';
import { copyFileSync, mkdirSync, mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';

const WEEK = 7 * 24 * 3600 * 1000;
const copies = mkdtempSync(`${tmpdir()}/long-detour-quality-`);
process.on('exit', () => rmSync(copies, { recursive: true }));
let visits = 0;

/** One visit of two minutes. `cost` is a frame's fixed part and the part that grows with the pixels. */
async function visit({ cost, search = '', store = {}, beat = 16.7, busy = () => 0, then = () => {} }) {
  const page = new EventTarget();
  const stage = { style: {} };
  let frame;
  let clock = 0;
  Object.assign(globalThis, {
    window: globalThis, location: { search }, innerWidth: 1000, innerHeight: 600, devicePixelRatio: 1,
    document: { getElementById: () => stage, hidden: false },
    localStorage: { getItem: key => store[key] ?? null, setItem: (key, value) => { store[key] = String(value); } },
    addEventListener: page.addEventListener.bind(page), dispatchEvent: page.dispatchEvent.bind(page),
    requestAnimationFrame: next => { frame = next; },
  });
  performance.now = () => clock;
  // The two share one `quality.js`, so each visit gets copies of its own.
  const { quality, pace } = await load(++visits);
  const began = quality.quality();
  pace.watch();
  while (clock < 120_000) {
    const [fixed, pixels] = cost[quality.quality()] ?? cost.normal;
    const share = parseFloat(stage.style.width) / 1000;
    clock += Math.ceil((fixed + pixels * share * share + busy(clock / 1000)) / beat) * beat;
    frame(clock);
  }
  then(quality);
  return { began, ended: quality.quality(), share: window.longDetourPace().wanted, store };
}

async function load(visit) {
  const folder = `${copies}/${visit}`;
  mkdirSync(folder);
  for (const file of ['names.js', 'pacer.js', 'share.js', 'quality.js', 'pace.js']) {
    copyFileSync(new URL(file, import.meta.url), `${folder}/${file}`);
  }
  return { quality: await import(`${folder}/quality.js`), pace: await import(`${folder}/pace.js`) };
}

const fast = { normal: [6, 7] };
const slow = { normal: [9, 17], low: [6, 9] };

let r = await visit({ cost: fast });
assert.deepEqual([r.ended, r.share, r.store], ['normal', 1, {}], 'a fast one stays in normal');

r = await visit({ cost: slow });
assert.deepEqual([r.began, r.ended, r.share], ['normal', 'low', 1], 'a slow one gets low, and sharp');

const { store } = r;
r = await visit({ cost: slow, store });
assert.equal(r.began, 'low', 'the next time it begins there');

store['long-detour too slow'] = String(Date.now() - WEEK - 1);
r = await visit({ cost: fast, store });
assert.deepEqual([r.began, r.ended], ['normal', 'normal'], 'after a week normal is tried again');

r = await visit({ cost: slow, store: { 'long-detour quality': 'high' } });
assert.equal(r.ended, 'high', 'what somebody chose stays');

r = await visit({ cost: slow, then: quality => quality.choose('normal') });
r = await visit({ cost: slow, store: r.store });
assert.deepEqual([r.began, r.ended], ['normal', 'normal'], 'also when they chose normal after all');

r = await visit({ cost: slow, search: '?auto' });
assert.equal(r.ended, 'normal', 'a measurement keeps its setting');

r = await visit({ cost: fast, beat: 33.3 });
assert.deepEqual([r.ended, r.share], ['normal', 1], 'a battery saver at 30 changes nothing');

r = await visit({ cost: fast, busy: time => (time > 10 && time < 20 ? 12 : 0) });
assert.deepEqual([r.ended, r.share], ['normal', 1], 'nor do ten busy seconds');

console.log(`ok   the graphics setting somebody new gets: ${visits} visits`);

for (const [search, store, car] of [
  ['', {}, 'howl'], ['?place=track', {}, 'racer'],
  ['?place=track', { 'long-detour car': 'concept' }, 'concept'], ['?place=track&car=howl', {}, 'howl'],
  ['', { 'long-detour car': 'racer' }, 'racer'],
]) {
  await visit({ cost: fast, search, store, then: quality => assert.equal(quality.car, car, `${search} ${JSON.stringify(store)}`) });
}
