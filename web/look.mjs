// Drives off the road by hand, into what stands there, and watches it again. In place of look.mjs on a try branch.
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { join, resolve } from 'node:path';
import { open, serve, wait } from './browser.mjs';
import { FLAGS, source } from './virtual-mac.mjs';
const [dist, list, out] = process.argv.slice(2);
const lines = (await readFile(list, 'utf8')).split('\n').map(l => l.trim()).filter(l => l && !/^(#|build )/.test(l));
await mkdir(out, { recursive: true });
const site = await serve(resolve(dist)), b = await open(960, 540, { card: true, more: FLAGS });
await b.call('Page.addScriptToEvaluateOnNewDocument', { source });
for (const line of lines) {
  const [name, turn, hold, query] = line.split(/\s+/);
  const key = (type, k) => b.call('Input.dispatchKeyEvent', { type, code: `Key${k}`, key: k.toLowerCase(), windowsVirtualKeyCode: k.charCodeAt(0) });
  await b.call('Page.navigate', { url: `${site.address}?scale=1&${query}` });
  await wait(1);
  if (!await Promise.race([b.started(), wait(60).then(() => false)])) { console.error(name, 'did not start'); continue; }
  let n = 0;
  const shot = async what => { await writeFile(join(out, `${name}-${String(n++).padStart(2, '0')}-${what}.png`), await b.page()); };
  await wait(3);
  await key('keyDown', 'W'); await wait(6); await shot('fast');
  await key('keyDown', turn); await wait(Number(hold)); await key('keyUp', turn);
  for (let i = 0; i < 6; i++) { await wait(0.7); await shot('off'); }
  await key('keyUp', 'W'); await wait(1.5); await shot('rest');
  await key('keyDown', 'V'); await wait(0.1); await key('keyUp', 'V');
  for (let i = 0; i < 8; i++) { await wait(1.2); await shot('again'); }
  await key('keyDown', 'V'); await wait(0.1); await key('keyUp', 'V'); await wait(3); await shot('after');
  console.log(name, 'done');
}
await b.close(); site.stop(); process.exit(0);
