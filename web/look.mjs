// On my own branch only: what squeezed pictures do to the start, with the screen's frame limit, as visitors have it.
import { copyFile, mkdir, writeFile } from 'node:fs/promises';
import { join, resolve } from 'node:path';
import { open, serve, wait } from './browser.mjs';
import { FLAGS, source } from './virtual-mac.mjs';
const [dist, , out] = process.argv.slice(2);
await mkdir(out, { recursive: true });
for (const name of ['beside.js', 'late.js']) await copyFile(`web/${name}`, `${dist}/${name}`);
const site = await serve(resolve(dist));
const rec = `(() => { const long = window.long_ = []; const raf = window.requestAnimationFrame.bind(window);
  window.requestAnimationFrame = f => raf(t => { const a = performance.now(); f(t); long.push([a, performance.now() - a]); });
  window.sent_ = [0, 0, 0, 0]; const ct = GPUDevice.prototype.createTexture; GPUDevice.prototype.createTexture = function (what) { if (/^late:/.test(what.label)) sent_[3]++; return ct.call(this, what); }; const w = GPUQueue.prototype.writeTexture;
  GPUQueue.prototype.writeTexture = function (...a) { const t = performance.now(); w.apply(this, a); sent_[0] += performance.now() - t; sent_[1] += (a[1].byteLength ?? 0) && Math.min(a[1].byteLength, (a[2].bytesPerRow ?? 0) * Math.ceil((a[3][1] ?? a[3].height ?? 1) / (a[2].bytesPerRow && a[2].bytesPerRow < (a[3][0] ?? a[3].width) * 4.1 - a[2].bytesPerRow * 0 && /^bc/.test(a[0].texture.format) ? 4 : 1)) * (a[3].depthOrArrayLayers ?? 1)); sent_[2]++; }; })();`;
const all = []; const from = Date.now(); const order = ['now', 'late-whole', 'late-squeezed']; const tries = { now: 'unsqueezed,nolate', 'late-whole': 'unsqueezed', 'late-squeezed': 'nothing' };
for (let r = 0; r < 8; r++) for (const place of ['road', 'track']) for (let k = 0; k < 3; k++) {
  if (Date.now() - from > 10.5 * 60e3) continue;
  const who = order[(k + r) % 3];
  const browser = await open(1280, 720, { card: true, more: FLAGS });
  for (const text of [rec, source]) await browser.call('Page.addScriptToEvaluateOnNewDocument', { source: text });
  await browser.call('Page.navigate', { url: `${site.address}?scale=1&quality=normal&auto&${place === 'track' ? 'place=track&car=racer&' : ''}try=${tries[who]}` });
  await wait(1);
  await Promise.race([browser.started(), wait(80)]);
  const shows = await browser.evaluate('performance.now()');
  await wait(5);
  const got = JSON.parse(await browser.evaluate(`(() => { const first = long_.reduce((a, b) => b[1] > a[1] ? b : a); return JSON.stringify({ bc: longDetourSqueezes(), sent: sent_, first: first[0], took: first[1], stops: long_.slice(1).map((x, i) => [long_[i][0], x[0] - long_[i][0]]).filter(g => g[1] > 150) }); })()`));
  all.push({ place, who, r, ...got, shows, stops: got.stops.filter(g => g[0] + g[1] > shows).map(g => [+((g[0] - shows) / 1e3).toFixed(1), Math.round(g[1])]) });
  await writeFile(join(out, 'stops.json'), JSON.stringify(all));
  if (r === 0) await writeFile(join(out, `${place}-${who}.png`), Buffer.from((await browser.call('Page.captureScreenshot')).data, 'base64'));
  await browser.close();
}
site.stop(); process.exit(0);
