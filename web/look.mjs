// The fault as it was found: into the barrier until a wheel is off, R, and a look from the front on both sides.
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { join, resolve } from 'node:path';
import { open, serve, wait } from './browser.mjs';
import { FLAGS, source } from './virtual-mac.mjs';
const [dist, list, out] = process.argv.slice(2);
const lines = (await readFile(list, 'utf8')).split('\n').map(l => l.trim()).filter(l => l && !/^(#|build )/.test(l));
await mkdir(out, { recursive: true });
const site = await serve(resolve(dist)), b = await open(960, 540, { card: true, more: FLAGS });
await b.call('Page.addScriptToEvaluateOnNewDocument', { source });
const names = { Space: ' ' };
for (const line of lines) {
  const [name, query] = line.split(/\s+/);
  const key = (type, k) => b.call('Input.dispatchKeyEvent', { type, code: names[k] ? k : `Key${k}`, key: names[k] ?? k.toLowerCase(), windowsVirtualKeyCode: (names[k] ?? k).charCodeAt(0) });
  const tap = async k => { await key('keyDown', k); await wait(0.1); await key('keyUp', k); };
  await b.call('Page.navigate', { url: `${site.address}?scale=1&${query}` });
  await wait(1);
  if (!await Promise.race([b.started(), wait(60).then(() => false)])) { console.error(name, 'did not start'); continue; }
  let n = 0;
  const shot = async what => { await writeFile(join(out, `${name}-${n++}-${what}.png`), await b.page()); };
  await wait(3); await shot('whole');
  await key('keyDown', 'W'); await wait(3.2);
  await key('keyDown', 'A'); await key('keyDown', 'Space'); await wait(1); await key('keyUp', 'Space');
  await wait(3.5); await key('keyUp', 'A'); await key('keyUp', 'W'); await wait(1); await shot('crashed');
  await tap('V'); await wait(1.2); await shot('again'); await tap('V'); await wait(1);
  await shot('wreck');
  await tap('R'); await wait(2.5); await shot('afterR');
  console.log(name, 'done');
}
await b.close(); site.stop(); process.exit(0);
