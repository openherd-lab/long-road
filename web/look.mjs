// On my own branch only: what the start waits for, step by step, on the first visit and on the next.
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { cpus } from 'node:os';
import { join, resolve } from 'node:path';
import { open, serve, wait } from './browser.mjs';
import { FLAGS, source } from './virtual-mac.mjs';
const [dist, , out] = process.argv.slice(2);
await mkdir(out, { recursive: true });
async function patch(file, pairs) {
  let text = await readFile(join(dist, file), 'utf8');
  for (const [a, b] of pairs) { if (!text.includes(a)) throw new Error(`${file}: ${a}`); text = text.replace(a, b); }
  await writeFile(join(dist, file), text);
}
await patch('index.html', [
  ['      await init({ module_or_path: wasm });', "      performance.mark('fetched'); await init({ module_or_path: wasm });"],
  ['    if (pipelines) {\n      say(', "    performance.mark('inited');\n    if (pipelines) {\n      say("],
  ['    await placed();', "    performance.mark('settled'); await placed(); performance.mark('placed');"],
]);
await patch('unpack.js', [
  ['busy.set(worker, one);', 'busy.set(worker, one); one.from = performance.now();'],
  ['      busy.get(worker)?.done(data);', '      { const one = busy.get(worker); if (one) (window.jobs_ ??= []).push([one.copies, one.webp.length, one.hasTime, Math.round(one.from), Math.round(performance.now())]); }\n      busy.get(worker)?.done(data);'],
]);
const rec = `(() => { window.calls_ = { shaders: 0, last: 0, frames: [] }; const raf = window.requestAnimationFrame.bind(window);
  window.requestAnimationFrame = f => raf(t => { const a = performance.now(); f(t); const b = performance.now(); if (calls_.frames.length < 60 && b - a > 30) calls_.frames.push([Math.round(a), Math.round(b - a)]); });
  for (const kind of ['Render', 'Compute']) { const name = 'create' + kind + 'PipelineAsync'; const make = GPUDevice.prototype[name]; GPUDevice.prototype[name] = function (...a) { calls_.shaders++; const p = make.apply(this, a); p.finally(() => { calls_.last = Math.round(performance.now()); }); return p; }; } })();`;
const site = await serve(resolve(dist));
const all = []; const from = Date.now();
console.log('cores', cpus().length);
for (let r = 0; r < 6; r++) for (const place of ['road', 'track']) {
  if (Date.now() - from > 9 * 60e3) continue;
  const browser = await open(1280, 720, { card: true, more: FLAGS });
  for (const text of [rec, source]) await browser.call('Page.addScriptToEvaluateOnNewDocument', { source: text });
  for (const visit of ['first', 'next']) {
    await browser.call('Page.navigate', { url: `${site.address}?scale=1&quality=normal&auto&v=${visit}&${place === 'track' ? 'place=track&car=racer' : ''}` });
    await wait(1);
    await Promise.race([browser.started(), wait(70)]);
    const shows = await browser.evaluate('performance.now()');
    await wait(3);
    const got = JSON.parse(await browser.evaluate(`JSON.stringify({ cores: navigator.hardwareConcurrency, marks: Object.fromEntries(performance.getEntriesByType('mark').map(m => [m.name, Math.round(m.startTime)])), jobs: window.jobs_, ...calls_ })`));
    all.push({ place, visit, r, shows: Math.round(shows), ...got });
    console.log(place, visit, r, Math.round(shows), JSON.stringify(got.marks), got.last);
    await writeFile(join(out, 'steps.json'), JSON.stringify(all));
  }
  await browser.close();
}
site.stop(); process.exit(0);
