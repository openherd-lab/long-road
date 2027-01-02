// Plays the car's sound. crates/sound makes it, on the browser's own sound thread, so a slow
// frame in the game doesn't crackle. The game calls window.longDetourSound(...) once a frame.
let context, port, player, latest;
let station = 0;
const KEPT = 'long-detour muted';
let muted = false;
try { muted = !!localStorage.getItem(KEPT); } catch { /* It sounds, then. */ }

// While it's silent nothing is sent: it would pile up, and all be heard at once.
const send = (...message) => {
  if (context?.state !== 'running') return;
  if (port) port.postMessage(message);
  else player?.[message[0]](...message.slice(1));
};
// Your car's engine, as loops (crates/sound/src/revs.rs): the pickup's V8 or the others' six. Until
// they're there, and without them, crates/sound/src/engine.rs plays.
const PICKUP = 3;
let engine;
let v8 = 0;
const fetchEngine = async () => {
  v8 = Number(window.longDetourCar?.() === PICKUP);
  const answer = await fetch(v8 ? './howl.revs' : './ironvale.revs');
  if (!answer.ok) throw new Error(`${answer.url}: ${answer.status}`);
  engine = await answer.arrayBuffer();
  putIn();
};
function putIn() {
  if (!engine) return;
  if (port) port.postMessage(['fit', engine, v8]);
  else if (player) {
    new Uint8Array(player.memory.buffer, player.room(engine.byteLength), engine.byteLength).set(new Uint8Array(engine));
    player.engine(v8);
  }
}
let asked = false;
window.longDetourSound = (...drive) => {
  latest = drive;
  if (!asked) {
    asked = true;
    fetchEngine().catch(error => console.warn('No engine of its own:', error));
  }
  send('set', ...drive);
};
// Rain, horns and the nearest other car: see `Around` in crates/sound/src/around.rs.
window.longDetourAround = (...around) => send('around', ...around);
// Metal, scraping, glass, plastic, leaves, water and where: see `Smash` in crates/sound/src/crash.rs.
window.longDetourSmash = (...smash) => send('smash', ...smash);
// Lightning, this many metres away.
window.longDetourThunder = metres => send('thunder', metres);
window.longDetourBang = metres => send('bang', metres);
// The radio: 0 is off, 1.. the stations.
window.longDetourRadio = number => {
  station = number;
  send('tune', number);
};

function catchUp() {
  if (latest) send('set', ...latest);
  send('tune', station);
}

async function start() {
  context = new AudioContext({ latencyHint: 'interactive' });
  context.onstatechange = catchUp;
  if (document.hidden) context.suspend();
  const bytes = await (await fetch('./sound.wasm')).arrayBuffer();
  let node;
  if (context.audioWorklet) {
    await context.audioWorklet.addModule('./sound-worklet.js');
    node = new AudioWorkletNode(context, 'car', {
      numberOfInputs: 0, outputChannelCount: [2], processorOptions: { bytes },
    });
    port = node.port;
  } else {
    // Browsers keep worklets for https and localhost. Over plain http on a home network, this.
    const { instance: { exports } } = await WebAssembly.instantiate(bytes, {});
    exports._initialize?.();
    exports.start(context.sampleRate);
    player = exports;
    node = context.createScriptProcessor(1024, 0, 2);
    node.onaudioprocess = ({ outputBuffer }) => {
      const at = exports.render(1024);
      for (const side of [0, 1]) {
        outputBuffer.copyToChannel(new Float32Array(exports.memory.buffer, at + side * 4096, 1024), side);
      }
    };
  }
  putIn();
  catchUp();
  node.connect(context.destination);
}

// Making it takes the browser over 100 ms, which would be a hitch just as somebody sets off. So it's
// made early, while the page waits for the game.
const make = () => {
  if (!context) start().catch(error => console.warn('No sound:', error));
};
if (window.requestIdleCallback) requestIdleCallback(make, { timeout: 2000 });
else setTimeout(make, 300);

/** Whether the game can't go on. */
let silenced = false;
/** Silent for good, until the page is loaded anew: see lost.js. */
window.longDetourSilence = () => {
  silenced = true;
  context?.suspend();
};

// A browser stays silent until the page is touched.
function wake() {
  make();
  if (context?.state === 'suspended' && !document.hidden && !muted && !silenced) context.resume();
}
for (const type of ['keydown', 'pointerdown', 'touchend']) {
  window.addEventListener(type, wake, { capture: true, passive: true });
}
// Pressing a gamepad's button doesn't count as touching the page everywhere, but where it does:
window.addEventListener('gamepadconnected', wake);

window.longDetourMuted = () => muted;
/** Turns it off or on, also for the next time. U does, and the settings in the menu. */
window.longDetourMute = off => {
  muted = off;
  try { muted ? localStorage.setItem(KEPT, 1) : localStorage.removeItem(KEPT); } catch { /* Only for now. */ }
  if (muted) context?.suspend(); else wake();
  dispatchEvent(new Event('long-detour-sound'));
};
window.addEventListener('keydown', event => {
  if (event.code === 'KeyU' && !event.repeat) window.longDetourMute(!muted);
}, { capture: true });

document.addEventListener('visibilitychange', () => {
  if (!context) return;
  if (document.hidden) context.suspend(); else if (!muted && !silenced) context.resume();
});
window.longDetourStation = () => station;
window.longDetourSoundState = () => context?.state ?? 'none';
