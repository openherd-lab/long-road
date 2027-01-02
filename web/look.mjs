// C twice, in each car: behind, bonnet, behind again. In place of look.mjs on a try branch.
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
  const [name, query] = line.split(/\s+/);
  const key = (type, k) => b.call('Input.dispatchKeyEvent', { type, code: `Key${k}`, key: k.toLowerCase(), windowsVirtualKeyCode: k.charCodeAt(0) });
  await b.call('Page.navigate', { url: `${site.address}?scale=1&${query}` });
  await wait(1);
  if (!await Promise.race([b.started(), wait(60).then(() => false)])) { console.error(name, 'did not start'); continue; }
  await wait(5);
  for (let i = 0; i < 3; i++) {
    await writeFile(join(out, `${name}-${i}.png`), await b.page());
    await key('keyDown', 'C'); await wait(0.1); await key('keyUp', 'C'); await wait(1);
  }
}
await b.close(); site.stop(); process.exit(0);
