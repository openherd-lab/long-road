// Where the processor's time goes, by function: for a build with names (`NAMES=1 web/build.sh`).
// Nothing is drawn, so it's only the game's own work. Waiting for the drawing counts, too: without a
// graphics card most of `writeBuffer` is that. `--card` draws with the computer's card, and
// without the screen's limit on frames, except for the start.
// `--start` looks at the start instead: from the page's first moment until the game has drawn a picture.
// node web/profile.mjs DIST [--start] [--card] [--quality high] [--try nomirror] [--at 60] [--seconds 20]
//   [--size 1920x1080] [--lines 45] [--save x.cpuprofile] [--also 'place=track&car=racer']
import { writeFile } from 'node:fs/promises';
import { parseArgs } from 'node:util';
import { open, serve, wait } from './browser.mjs';

const { values, positionals: [dist] } = parseArgs({
  allowPositionals: true,
  options: {
    quality: { type: 'string', default: 'high' }, try: { type: 'string', default: '' },
    at: { type: 'string', default: '60' }, seconds: { type: 'string', default: '20' },
    size: { type: 'string', default: '960x540' }, card: { type: 'boolean', default: false },
    start: { type: 'boolean', default: false },
    save: { type: 'string' }, also: { type: 'string', default: '' },
    lines: { type: 'string', default: '45' },
  },
});
if (!dist) throw new Error('node web/profile.mjs DIST');

/** A system's own name, which stands last in its type; of anything else, its name without the hashes. */
function short(name) {
  const plain = name.replace(/\[[0-9a-f]{12,}\]/g, '');
  const system = plain.match(/FunctionSystem<.*\(\), ([^()]+)> as bevy_ecs::system::system::System>/);
  return (system ? `system ${system[1]}` : plain || '(no name)').slice(0, 170);
}

/** Milliseconds of each function: alone, and with all it calls. */
function sums({ nodes, samples, timeDeltas }) {
  const byId = new Map(nodes.map(node => [node.id, node]));
  for (const node of nodes) for (const child of node.children ?? []) byId.get(child).parent = node;
  const alone = new Map();
  const withAll = new Map();
  const add = (sum, name, ms) => sum.set(name, (sum.get(name) ?? 0) + ms);
  samples.forEach((id, i) => {
    const ms = timeDeltas[i] / 1000;
    let node = byId.get(id);
    add(alone, short(node.callFrame.functionName), ms);
    // A function that calls itself counts once.
    const seen = new Set();
    for (; node; node = node.parent) seen.add(short(node.callFrame.functionName));
    for (const name of seen) add(withAll, name, ms);
  });
  return { alone, withAll };
}

function print(title, sum, frames) {
  console.log(`\n${title}, ms a frame`);
  const most = [...sum].sort((a, b) => b[1] - a[1]).slice(0, Number(values.lines));
  for (const [name, ms] of most) console.log(`${(ms / frames).toFixed(3).padStart(8)}  ${name}`);
}

const site = await serve(dist);
const browser = await open(...values.size.split('x').map(Number), { card: values.card, free: values.card && !values.start });
try {
  await browser.call('Page.addScriptToEvaluateOnNewDocument', { source: `
    window.frames_ = 0;
    window.draw_?.(false);
    (function tick() { window.frames_++; requestAnimationFrame(tick); })();` });
  const asks = `plain&scale=1&quality=${values.quality}&try=${values.try}&at=${values.at}&auto&${values.also}`;
  await browser.call('Profiler.enable');
  await browser.call('Profiler.setSamplingInterval', { interval: 500 });
  if (values.start) await browser.call('Profiler.start');
  await browser.call('Page.navigate', { url: `${site.address}?${asks}` });
  await wait(0.5);
  if (!await browser.started()) throw new Error('The game did not start');
  if (values.start) {
    // The page may count as started a moment before the game's first frame, which is most of it.
    await browser.evaluate('new Promise(done => { let left = 4; (function one() { left-- ? requestAnimationFrame(one) : done(); })(); })');
    const { profile } = await browser.call('Profiler.stop');
    if (values.save) await writeFile(values.save, JSON.stringify(profile));
    const { alone, withAll } = sums(profile);
    print('The start, alone', alone, 1);
    print('The start, with all they call', withAll, 1);
    process.exit(0);
  }
  // Its first frames wait for the shaders, which take minutes without a graphics card.
  await browser.evaluate('window.frames_ = 0');
  while (await browser.evaluate('window.frames_') < 200) await wait(0.5);
  console.log(`running after ${Math.round(performance.now() / 1000)} s`);
  const before = await browser.evaluate('window.frames_');
  const used = await browser.used();
  await browser.call('Profiler.start');
  await wait(Number(values.seconds));
  const { profile } = await browser.call('Profiler.stop');
  const frames = await browser.evaluate('window.frames_') - before;
  // For Chrome's own view of it, under Performance, "Load profile".
  if (values.save) await writeFile(values.save, JSON.stringify(profile));
  const now = await browser.used();
  const each = kind => `${((now[kind] - used[kind]) * 1000 / frames).toFixed(1)} ms`;
  const { alone, withAll } = sums(profile);
  console.log(`${frames} frames in ${values.seconds} s. Processor a frame: the page ${each('game')}, Chrome's drawing ${each('drawing')}.`);
  print('Alone', alone, frames);
  print('With all they call', withAll, frames);
} finally {
  await browser.close();
  site.stop();
}
