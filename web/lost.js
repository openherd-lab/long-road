// A graphics card can be lost while somebody plays: its driver was updated, its process crashed, the
// computer slept. Nothing is drawn from then on, and only the whole page anew helps, so the page says so.
// Without the browser: node web/lost.test.mjs

// After a crash of its graphics process, Chrome gives a page no card for two minutes, unless the person loads it
// again with the browser's own button (`kBlockedDomainExpirationPeriod` in its gpu_data_manager_impl_private.cc).
const HELD = 3 * 60_000;
const KEY = 'long-detour card lost';
/** Whether it was lost in this tab so short a while ago that the browser may still hold it back. */
export function lately(now = Date.now()) {
  // A browser may refuse to keep things. Then nobody knows.
  try { return now - Number(sessionStorage.getItem(KEY) ?? -Infinity) < HELD; } catch { return false; }
}
const remember = () => { try { sessionStorage.setItem(KEY, Date.now()); } catch { /* As above. */ } };

/**
 * Calls `tell` once if a card that `Adapter` gives out is lost, or if it gives out none, without which the game
 * never starts. Not when the page itself lets it go.
 */
export function whenLost(tell, Adapter = globalThis.GPUAdapter) {
  let told = false;
  const gone = why => {
    if (told) return;
    told = true;
    remember();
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
