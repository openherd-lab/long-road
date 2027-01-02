// node shares.mjs TREE DIST QUERY...: draws and triangles of one frame, by pass and by what the shader says it is, the most first.
const [tree, dist, ...queries] = process.argv.slice(2);
const { open, serve, wait } = await import(`${tree}/web/browser.mjs`);
const spy = () => {
  const code = new WeakMap(), what = new WeakMap(), pass = new WeakMap(), ids = new WeakMap();
  let next = 0; window.frames_ = 0; const tick = () => { if (window.keep_) window.frames_++; requestAnimationFrame(tick); }; requestAnimationFrame(tick); window.passes_ = []; window.pipes_ = {};
  const wrap = (kind, name, f) => { const o = kind.prototype[name]; kind.prototype[name] = function (...a) { const r = o.apply(this, a); try { f(this, a, r); } catch (e) { window.spyError_ = String(e); } return r; }; };
  wrap(GPUDevice, 'createShaderModule', (_, [d], r) => code.set(r, d.code));
  const pipe = ([d], r) => {
    const text = code.get(d.fragment?.module) ?? ''; const id = ++next; what.set(r, id);
    const words = [...new Set([...text.matchAll(/fn\s+(\w+)/g)].map(m => m[1]))];
    window.pipes_[id] = { label: d.label, size: text.length, blend: !!d.fragment?.targets?.some(t => t?.blend), write: d.depthStencil?.depthWriteEnabled, compare: d.depthStencil?.depthCompare, words: [...new Set([...text.matchAll(/long_detour_(?:look_|)(\w+?)_/g)].map(m => m[1]))], discard: /\bdiscard\b/.test(text), track: /kerb|rubber|TRACK|lap/i.test(text) };
  };
  wrap(GPUDevice, 'createRenderPipeline', (_, a, r) => pipe(a, r));
  const later = GPUDevice.prototype.createRenderPipelineAsync;
  GPUDevice.prototype.createRenderPipelineAsync = async function (...a) { const r = await later.apply(this, a); pipe(a, r); return r; };
  wrap(GPUCommandEncoder, 'beginRenderPass', (_, [d], r) => { const p = { label: d.label, runs: [], group: '' }; pass.set(r, p); if (window.keep_) window.passes_.push(p); });
  const idOf = g => { if (!ids.has(g)) ids.set(g, ids.size_ = (ids.size_ ?? 0) + 1); return ids.get(g); };
  wrap(GPURenderPassEncoder, 'setPipeline', (p, [x]) => { pass.get(p).now = what.get(x); });
  wrap(GPURenderPassEncoder, 'setBindGroup', (p, [i, g]) => { if (i === 3 && g) pass.get(p).group = idOf(g); });
  for (const name of ['draw', 'drawIndexed', 'drawIndirect', 'drawIndexedIndirect']) wrap(GPURenderPassEncoder, name, (p, a) => {
    const q = pass.get(p), last = q.runs.at(-1), corners = name.endsWith('Indirect') ? 0 : a[0] * (a[1] ?? 1);
    if (last && last[0] === q.now && last[1] === q.group) { last[2]++; last[3] += corners; } else q.runs.push([q.now, q.group, 1, corners]);
  });
};
const { address } = await serve(dist);
for (const query of queries) {
  const browser = await open(1920, 1080, { card: true });
  await browser.call('Page.addScriptToEvaluateOnNewDocument', { source: `(${spy})()` });
  await browser.call('Page.navigate', { url: `${address}?plain&quality=normal&${query}` });
  await wait(0.5);
  if (!await browser.started()) console.log('SHARE did not start');
  await wait(10);
  await browser.evaluate('window.keep_ = true');
  for (let i = 0; i < 40 && await browser.evaluate("window.frames_") < 30; i++) await wait(0.5);
  const all = JSON.parse(await browser.evaluate(`(() => { window.keep_ = false; const sums = {}; for (const p of window.passes_) for (const [id, , draws, corners] of p.runs) { const q = window.pipes_[id] ?? {}; const key = [p.label, q.label, (q.words ?? []).join(','), q.size, q.discard ? 'holes' : ''].join(' ; '); const s = sums[key] ??= [0, 0]; s[0] += draws; s[1] += corners / 3; } return JSON.stringify({ sums, frames: window.frames_, error: window.spyError_ }); })()`));
  const list = Object.entries(all.sums).map(([k, [d, t]]) => [k, d / all.frames, t / all.frames]).sort((a, b) => b[2] - a[2]);
  console.log(`SHARE == ${query}: ${all.frames} frames, draws ${list.reduce((s, x) => s + x[1], 0).toFixed(0)}, triangles ${(list.reduce((s, x) => s + x[2], 0) / 1e3).toFixed(0)}k ${all.error ?? ''}`);
  for (const [k, d, t] of list.slice(0, 26)) console.log(`SHARE ${(t / 1e3).toFixed(0)}k tri ${d.toFixed(0)} draws ${k}`);
  await browser.close();
}
process.exit(0);
