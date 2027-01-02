// A graphics card can be lost while somebody plays: its driver was updated, its process crashed, the
// computer slept. Nothing is drawn from then on, and only the whole page anew helps, so the page says so.
// Without the browser: node web/lost.test.mjs

/**
 * Calls `tell` once if a card that `Adapter` gives out is lost, or if it gives out none, without which the game
 * never starts. Not when the page itself lets it go.
 */
export function whenLost(tell, Adapter = globalThis.GPUAdapter) {
  let told = false;
  const gone = why => {
    if (told) return;
    told = true;
    console.error(`The graphics card was lost: ${why}`);
    tell();
  };
  const ask = Adapter.prototype.requestDevice;
  Adapter.prototype.requestDevice = async function (...what) {
    const device = await ask.apply(this, what).catch(error => {
      gone(error.message);
      throw error;
    });
    device.lost.then(({ reason, message }) => {
      if (reason !== 'destroyed') gone(message);
    });
    return device;
  };
}
