// A graphics card can be lost while somebody plays: its driver was updated, its process crashed, the
// computer slept. Nothing is drawn from then on, and only the whole page anew helps, so the page says so.
// Without the browser: node web/lost.test.mjs

/** Calls `tell` once if a card that `Adapter` gives out is lost, but not when the page itself lets it go. */
export function whenLost(tell, Adapter = globalThis.GPUAdapter) {
  let told = false;
  const ask = Adapter.prototype.requestDevice;
  Adapter.prototype.requestDevice = async function (...what) {
    const device = await ask.apply(this, what);
    device.lost.then(({ reason, message }) => {
      if (reason === 'destroyed' || told) return;
      told = true;
      console.error(`The graphics card was lost: ${message}`);
      tell();
    });
    return device;
  };
}
