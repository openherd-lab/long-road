// A headless Chromium with software WebGPU, and a server for a build of the game. For the checks:
// `shot.mjs` and `speed.mjs`. Needs Node 22+ and chromium (or CHROMIUM=path).
import { spawn } from 'node:child_process';
import { createServer } from 'node:http';
import { mkdtemp, readFile, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

const types = { html: 'text/html', css: 'text/css', js: 'text/javascript', wasm: 'application/wasm', svg: 'image/svg+xml' };

/** Serves a folder. Returns its address and how to stop. */
export async function serve(folder) {
  const server = createServer(async (request, response) => {
    const name = request.url.split('?')[0].slice(1).replace(/(^|\/)$/, '$1index.html');
    const body = name.includes('..') ? null : await readFile(join(resolve(folder), name)).catch(() => null);
    if (!body) return response.writeHead(404).end();
    const type = types[name.split('.').pop()] ?? 'application/octet-stream';
    response.writeHead(200, { 'Content-Type': type }).end(body);
  });
  await new Promise(done => server.listen(0, '127.0.0.1', done));
  return { address: `http://127.0.0.1:${server.address().port}/`, stop: () => server.close() };
}

// Stopped from outside, a script would leave its browsers running: only this way do they hear of it.
for (const stop of ['SIGTERM', 'SIGINT', 'SIGHUP']) process.once(stop, () => process.exit(1));

export const wait = seconds => new Promise(done => setTimeout(done, seconds * 1000));

const connect = async (address, heard) => {
  const socket = new WebSocket(address);
  await new Promise(open => { socket.onopen = open; });
  const waiting = new Map();
  let next = 0;
  socket.onmessage = ({ data }) => {
    const message = JSON.parse(data);
    waiting.get(message.id)?.(message.result);
    waiting.delete(message.id);
    heard?.(message);
  };
  return (method, params = {}) => new Promise(done => {
    waiting.set(++next, done);
    socket.send(JSON.stringify({ id: next, method, params }));
  });
};

// What the page says when something is wrong. winit leaves its loop by throwing; that isn't an error.
const complain = ({ method, params }) => {
  if (method === 'Runtime.consoleAPICalled' && ['error', 'warning'].includes(params.type)) {
    const text = params.args.map(a => a.value ?? a.description ?? '').join(' ');
    console.log(`[${params.type}]`, text.replace(/%c|color:[^;]*;?|background:[^;]*;?/g, '').slice(0, 600));
  }
  if (method === 'Runtime.exceptionThrown') {
    const { exception, text } = params.exceptionDetails;
    const message = exception?.description ?? text;
    if (!message.includes('control flow')) console.log('[exception]', message.slice(0, 600));
  }
};

// Chrome only draws WebGPU without a graphics card when asked. Without the last three, the first
// thing drawn into a canvas ends its graphics process.
const SOFTWARE = [
  '--enable-unsafe-swiftshader', '--use-angle=swiftshader', '--ignore-gpu-blocklist',
  '--enable-unsafe-webgpu', '--use-webgpu-adapter=swiftshader',
  '--enable-features=Vulkan', '--use-vulkan=swiftshader', '--disable-vulkan-surface',
  // Shaders take long to compile here, and Chrome would take that for a hang and end it.
  '--disable-gpu-watchdog',
];

// Runs in the page. Drawn in software, a WebGPU canvas is missing from the browser's own pictures of
// the page, so this copies what the game drew at the end of a frame, before the browser takes it.
const watchCanvas = () => {
  let context, device, drawn, wanted;
  // Drawn by the processor, a frame takes seconds. Most needn't be drawn: the game still does all its
  // own work, and only what it draws is left out.
  let drawing = true;
  /** Whether frames are drawn that nobody takes a picture of. */
  window.draw_ = on => { drawing = on; };
  for (const name of ['draw', 'drawIndexed', 'drawIndirect', 'drawIndexedIndirect']) {
    const draw = GPURenderPassEncoder.prototype[name];
    GPURenderPassEncoder.prototype[name] = function (...a) {
      if (drawing || wanted) draw.apply(this, a);
    };
  }
  const { configure, getCurrentTexture } = GPUCanvasContext.prototype;
  GPUCanvasContext.prototype.configure = function (how) {
    [context, device] = [this, how.device];
    const usage = (how.usage ?? GPUTextureUsage.RENDER_ATTACHMENT) | GPUTextureUsage.COPY_SRC;
    return configure.call(this, { ...how, usage });
  };
  GPUCanvasContext.prototype.getCurrentTexture = function () {
    const texture = getCurrentTexture.call(this);
    if (this === context) drawn = texture;
    return texture;
  };
  const copy = async texture => {
    const { width, height, format } = texture;
    const bytesPerRow = Math.ceil(width * 4 / 256) * 256;
    const buffer = device.createBuffer({
      size: bytesPerRow * height, usage: GPUBufferUsage.COPY_DST | GPUBufferUsage.MAP_READ,
    });
    const encoder = device.createCommandEncoder();
    encoder.copyTextureToBuffer({ texture }, { buffer, bytesPerRow }, [width, height]);
    device.queue.submit([encoder.finish()]);
    await buffer.mapAsync(GPUMapMode.READ);
    const from = new Uint8Array(buffer.getMappedRange());
    const image = new ImageData(width, height);
    const [red, blue] = format.startsWith('bgra') ? [2, 0] : [0, 2];
    for (let y = 0; y < height; y++) {
      for (let x = 0; x < width; x++) {
        const [i, k] = [y * bytesPerRow + x * 4, (y * width + x) * 4];
        image.data.set([from[i + red], from[i + 1], from[i + blue], 255], k);
      }
    }
    buffer.destroy();
    const paper = new OffscreenCanvas(width, height);
    paper.getContext('2d').putImageData(image, 0, 0);
    const reader = new FileReader();
    reader.readAsDataURL(await paper.convertToBlob());
    await new Promise(done => { reader.onload = done; });
    return reader.result.split(',')[1];
  };
  const next = window.requestAnimationFrame;
  window.requestAnimationFrame = callback => next.call(window, time => {
    drawn = null;
    callback(time);
    // The second one: a frame may still use something from the one before.
    if (!drawn || !wanted || wanted.frames-- > 0) return;
    const [ready, failed] = wanted.both;
    wanted = null;
    copy(drawn).then(ready, failed);
  });
  /** The next frame, as a PNG in base64. */
  window.picture_ = () => new Promise((...both) => { wanted = { both, frames: 1 }; });
};

// As many frames as the card and the processor can, not as many as the screen shows. Only for what a frame
// costs: a start and its stops are others without the limit, and nobody who visits has them (#366).
const FREE = ['--disable-frame-rate-limit', '--disable-gpu-vsync'];

/** Opens a browser with one page of this size; `webgpu: false` is one that doesn't have it, and
 * `card: true` draws with the computer's graphics card. `free` lets that go without the screen's limit. `more` is for Chrome. */
export async function open(width, height, { webgpu = true, card = false, free = false, more = [] } = {}) {
  // The page gets its size further down. The window is larger, because Chrome counts one of 320x180
  // as hidden and gives it no frames.
  if (free) console.log('Without the screen\'s limit on frames: says nothing about how a start feels, or its stops.');
  const how = card ? (free ? FREE : []) : webgpu ? SOFTWARE : ['--disable-blink-features=WebGPU'];
  const profile = await mkdtemp(join(tmpdir(), 'long-detour-'));
  const browser = spawn(process.env.CHROMIUM ?? 'chromium', [
    '--headless=new', '--no-sandbox', '--remote-debugging-port=0', `--user-data-dir=${profile}`,
    ...how, ...more, `--window-size=${Math.max(width, 960)},${Math.max(height, 540)}`, 'about:blank',
  ], { stdio: ['ignore', 'ignore', 'pipe'] });
  // Also when the check gives up on it.
  const end = () => browser.kill('SIGKILL');
  process.on('exit', end);
  browser.once('exit', () => process.off('exit', end));
  const port = await new Promise((found, failed) => {
    let text = '';
    browser.on('error', failed);
    browser.stderr.on('data', data => {
      text += data;
      const match = text.match(/127\.0\.0\.1:(\d+)\/devtools/);
      if (match) found(match[1]);
    });
  });
  const ask = async what => (await fetch(`http://127.0.0.1:${port}/json${what}`)).json();
  const page = (await ask('')).find(t => t.type === 'page');
  const call = await connect(page.webSocketDebuggerUrl, complain);
  const system = await connect((await ask('/version')).webSocketDebuggerUrl);
  await call('Runtime.enable');
  await call('Page.enable');
  if (webgpu && !card) await call('Page.addScriptToEvaluateOnNewDocument', { source: `(${watchCanvas})()` });
  await call('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false });

  const evaluate = async expression =>
    (await call('Runtime.evaluate', { expression, awaitPromise: true })).result?.value;
  return {
    call,
    evaluate,
    /** What the game draws next, as a PNG. The page's own words, over it, aren't in it. */
    picture: async () => Buffer.from(await evaluate('window.picture_()') ?? '', 'base64'),
    /** Whether to draw the frames in between, too: that takes seconds each. */
    draw: on => evaluate(`draw_(${on})`),
    /** The whole page, words and all, as a PNG; the game itself may be missing. */
    async page() {
      return Buffer.from((await call('Page.captureScreenshot', { format: 'png' })).data, 'base64');
    },
    key: (type, name, code) =>
      call('Input.dispatchKeyEvent', { type, key: name, code: name, windowsVirtualKeyCode: code }),
    /** Seconds of processor time so far, of the game's own work and of the drawing. */
    async used() {
      const { processInfo } = await system('SystemInfo.getProcessInfo');
      const seconds = kind => Math.max(0, ...processInfo.filter(p => p.type === kind).map(p => p.cpuTime));
      return { game: seconds('renderer'), drawing: seconds('GPU') };
    },
    /** Waits until the game has started; false, with its reason on the console, if it can't. */
    async started() {
      while (!await evaluate("document.getElementById('loading')?.classList.contains('done')")) {
        if (await evaluate("document.getElementById('bar')?.hidden")) {
          console.error(await evaluate("document.getElementById('loading').innerText"));
          return false;
        }
        await wait(0.1);
      }
      return true;
    },
    async close() {
      browser.kill();
      await wait(0.5);
      await rm(profile, { recursive: true, force: true, maxRetries: 5 }).catch(() => {});
    },
  };
}
