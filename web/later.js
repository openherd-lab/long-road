// Pictures the game only wants once it's under way, such as the race track's on the long road: each stays
// packed until it's asked for, and is unpacked beside the game, so no frame waits for it.

/**
 * `packed(name)` is the file, `helpers()` makes those who unpack (web/unpack.js): only when the first is
 * asked for, and anew when they've gone to rest.
 */
export function later(packed, helpers) {
  // By name: null while it's being unpacked, then the picture, or its file if that failed.
  const asked = new Map();
  let team;
  let open = 0;
  async function start(name, kind) {
    asked.set(name, null);
    open += 1;
    team ??= helpers();
    const mine = team;
    const picture = await mine.unpack(packed(name), kind);
    asked.set(name, picture ?? packed(name));
    open -= 1;
    // One that failed has gone to rest already, and would do nothing more.
    if (!picture || !open) {
      mine.end();
      if (team === mine) team = undefined;
    }
  }
  return {
    /** Asks for it with its small copies, the first time; `kind` as `copies` in web/unpack.js. True once it can be taken without waiting. */
    ready(name, kind) {
      if (!asked.has(name)) start(name, kind);
      return asked.get(name) !== null;
    },
    /** Gives it once: the picture, or its file, which the game unpacks itself. Undefined if nobody asked. */
    take(name) {
      const picture = asked.get(name);
      if (picture) asked.delete(name);
      return picture ?? undefined;
    },
  };
}
