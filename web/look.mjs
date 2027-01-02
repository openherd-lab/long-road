// Takes the pictures a list asks for, with a real graphics card: see "Without a graphics card of your
// own" in docs/speed.md. .github/workflows/look.yml runs it on a Mac at GitHub.
// node web/look.mjs DIST LIST OUT
// A line of the list is a name and what stands behind the ? in the address. `before` on a line of its
// own takes each a second time with the shaders as built, and `build NAME` is for the workflow.
import { mkdir, readFile, writeFile } from 'node:fs/promises';
import { join, resolve } from 'node:path';
import { open, serve, wait } from './browser.mjs';
import { FLAGS, source } from './virtual-mac.mjs';

const [dist, list, out] = process.argv.slice(2);
if (!out) throw new Error('node web/look.mjs DIST LIST OUT');
const lines = (await readFile(list, 'utf8')).split('\n').map(line => line.trim());
const asked = lines.filter(line => line && !/^(#|build |before$)/.test(line)).map(line => {
  const [, name, query] = line.match(/^([\w-]+)\s+\??(\S+)$/) ?? [];
  if (!name) throw new Error(`Not a name and an address: ${line}`);
  return { name, query };
});
const views = asked.flatMap(({ name, query }) => [
  { name, query: `looks=looks/&${query}` },
  ...lines.includes('before') ? [{ name: `${name}-before`, query }] : [],
]);

await mkdir(out, { recursive: true });
const site = await serve(resolve(dist));
const browser = await open(1280, 720, { card: true, more: FLAGS });
await browser.call('Page.addScriptToEvaluateOnNewDocument', { source });
// A shader that doesn't compile, for one, is only heard of here.
await browser.call('Page.addScriptToEvaluateOnNewDocument', { source: `
  const ask = GPUAdapter.prototype.requestDevice;
  GPUAdapter.prototype.requestDevice = async function (...a) {
    const device = await ask.apply(this, a);
    device.addEventListener('uncapturederror', ({ error }) => console.error(error.message.slice(0, 600)));
    return device;
  };` });
let missing = 0;
for (const { name, query } of views) {
  const began = Date.now();
  // Five seconds after the start, or at the `still=` asked for, the game stands still: what moves is at the same place each time.
  await browser.call('Page.navigate', { url: `${site.address}?scale=1${/quality=/.test(query) ? '' : '&quality=high'}&${query}${/still=/.test(query) ? '' : '&still=5'}` });
  await wait(1);
  const late = wait(90).then(() => false);
  if (!await Promise.race([browser.started(), late])) {
    console.error(`${name}: the game did not start`);
    missing++;
    continue;
  }
  await wait(20);
  await writeFile(join(out, `${name}.png`), await browser.page());
  console.log(`${name}, after ${((Date.now() - began) / 1000).toFixed(0)} s`);
}
await browser.close();
site.stop();
process.exit(missing ? 1 : 0);
