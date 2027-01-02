// On my own branch only: two builds in turns, how much room their textures take on the card and when the road shows.
import { execFileSync } from 'node:child_process';
import { mkdir, writeFile } from 'node:fs/promises';
import { join, resolve } from 'node:path';
import { open, serve, wait } from './browser.mjs';
import { FLAGS, source } from './virtual-mac.mjs';
const [dist, , out] = process.argv.slice(2);
await mkdir(out, { recursive: true });
const repo = process.env.GITHUB_REPOSITORY;
const gh = (...a) => execFileSync('gh', a, { encoding: 'utf8' }).trim();
const run = gh('run', 'list', '-R', repo, '-w', 'build.yml', '-s', 'success', '-b', 'build/lap92a', '-L', '1', '--json', 'databaseId', '-q', '.[0].databaseId');
gh('run', 'download', run, '-R', repo, '-n', 'dist-lap92a', '-D', 'before');
const sites = { before: await serve(resolve('before')), after: await serve(resolve(dist)) };
const rec = `(() => { window.room_ = { bytes: 0, many: 0, far: 0 };
  const make = GPUDevice.prototype.createTexture;
  GPUDevice.prototype.createTexture = function (what) {
    const made = make.call(this, what);
    const { width, height, depthOrArrayLayers: deep, mipLevelCount: levels, format, sampleCount } = made;
    const block = /^bc[14]/.test(format) ? [4, 8] : /^bc/.test(format) ? [4, 16] : [1, /32float|rgba16|rg32/.test(format) && !/^r32|depth32float$/.test(format) ? 8 : /^r8/.test(format) ? 1 : /^rg8|^r16/.test(format) ? 2 : 4];
    let sum = 0;
    for (let l = 0; l < levels; l++) sum += Math.ceil(Math.max(width >> l, 1) / block[0]) * Math.ceil(Math.max(height >> l, 1) / block[0]) * block[1];
    sum *= deep * sampleCount;
    if (!(what.usage & 16)) { room_.bytes += sum; room_.many++; if (/far/.test(what.label)) room_.far += sum; }
    return made;
  }; })();`;
const all = []; const from = Date.now();
for (let r = 0; r < 8; r++) for (const place of ['road', 'track']) for (const who of r % 2 ? ['after', 'before'] : ['before', 'after']) {
  if (Date.now() - from > 9.5 * 60e3) continue;
  const browser = await open(1280, 720, { card: true, more: FLAGS });
  for (const text of [rec, source]) await browser.call('Page.addScriptToEvaluateOnNewDocument', { source: text });
  await browser.call('Page.navigate', { url: `${sites[who].address}?scale=1&quality=normal&auto&${place === 'track' ? 'place=track&car=racer' : ''}` });
  await wait(1);
  await Promise.race([browser.started(), wait(80)]);
  const shows = await browser.evaluate('performance.now()');
  await wait(4);
  const room = JSON.parse(await browser.evaluate('JSON.stringify({ ...room_, bc: longDetourSqueezes() })'));
  all.push({ place, who, r, shows: Math.round(shows), ...room });
  console.log(JSON.stringify(all.at(-1)));
  await writeFile(join(out, 'room.json'), JSON.stringify(all));
  await browser.close();
}
for (const site of Object.values(sites)) site.stop();
process.exit(0);
