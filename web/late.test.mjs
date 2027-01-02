// node web/late.test.mjs
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { late, rows, size } from './late.js';

const read = name => new Uint8Array(readFileSync(new URL(`../game/assets/${name}`, import.meta.url)));
for (const [name, wide] of [['track/smooth_n.webp', 512]]) assert.deepEqual(size(read(name)), [wide, wide]);

// As `with_mips` and `squeeze` in crates/unpack lay them.
assert.deepEqual(rows(8, 4, 4, false).map(({ from, row }) => [from, row]), [[0, 32], [128, 16], [160, 8], [168, 4]]);
assert.deepEqual(rows(8, 4, 4, true).map(({ from, wide, high, row }) => [from, wide, high, row]), [[0, 8, 4, 32], [32, 4, 4, 16], [48, 4, 4, 16], [64, 4, 4, 16]]);

const webp = read('track/smooth_n.webp');
const unpackedHere = [];
const all = late(() => webp, async (_, kind) => { unpackedHere.push(kind); return 'here'; });
const wrote = [];
const queue = { writeTexture: ({ mipLevel, origin }, data) => mipLevel || wrote.push([origin[2], data]) };
const texture = label => ({ label, width: 8, height: 8, mipLevelCount: 2 });
let give;
all.add('a', 5, new Promise(done => { give = done; }));
all.add('b', 5, Promise.resolve(null));
assert.equal(new TextDecoder().decode(all.given('a')), 'picture:a');
assert.equal(all.given('c'), webp);
// Only as it's being made.
assert.deepEqual([...all.size('a', 5)], [512, 512]);
assert.deepEqual([all.size('a', 1).length, all.size('c', 5).length], [0, 0]);
all.made(queue, texture('some other'));
all.extra('late:5:a|b', 'noise');
all.made(queue, texture('late:5:a|b'));
let over = false;
const placed = all.placed().then(() => { over = true; });
await new Promise(done => setTimeout(done, 5));
// A helper that gave up: then it's unpacked here. The game's own layer comes last.
assert.deepEqual(wrote, [[2, 'noise'], [1, 'here']]);
assert.equal(over, false);
give('a');
await placed;
assert.deepEqual(wrote.at(-1), [0, 'a']);
// Given once.
assert.equal(all.size('a', 5).length, 0);
assert.deepEqual(unpackedHere, [5]);
console.log('late: fine');
