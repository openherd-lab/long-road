// Pictures the game needn't see itself: only the graphics card does. The game begins with empty room for
// them, which it knows by their sizes, and each goes there once a helper has unpacked it, while the loading
// page is still up and the shaders compile. So the game's first frame waits for none of them.

/** Width and height, as the picture's file says it. */
export function size(webp) {
  const at = new DataView(webp.buffer, webp.byteOffset, webp.byteLength);
  const kind = String.fromCharCode(...webp.subarray(12, 16));
  if (kind === 'VP8 ') return [at.getUint16(26, true) & 0x3fff, at.getUint16(28, true) & 0x3fff];
  if (kind === 'VP8L') {
    const both = at.getUint32(21, true);
    return [(both & 0x3fff) + 1, (both >>> 14 & 0x3fff) + 1];
  }
  return [24, 27].map(from => (at.getUint16(from, true) | at.getUint8(from + 2) << 16) + 1);
}

/** Where each of `levels` copies begins in the data, its size, and the bytes in a row: squeezed, that's a row of blocks. */
export function rows(w, h, levels, squeezed) {
  let from = 0;
  return Array.from({ length: levels }, (_, level) => {
    let [wide, high] = [Math.max(w >> level, 1), Math.max(h >> level, 1)];
    let [row, many] = [wide * 4, high];
    if (squeezed) {
      const across = Math.ceil(wide / 4);
      many = Math.ceil(high / 4);
      [wide, high, row] = [across * 4, many * 4, across * 16];
    }
    const copy = { from, wide, high, row };
    from += row * many;
    return copy;
  });
}

function write(queue, texture, z, data, squeezed) {
  const all = rows(texture.width, texture.height, texture.mipLevelCount, squeezed);
  for (const [mipLevel, { from, wide, high, row }] of all.entries()) {
    queue.writeTexture({ texture, mipLevel, origin: [0, 0, z] }, data, { offset: from, bytesPerRow: row }, [wide, high]);
  }
}

/** `file(name)` is the picture's file, `here(webp, kind)` unpacks one without a helper. */
export function late(file, here) {
  // By name: what it's made into, as `copies` in unpack.js says it, and the promise of it, or of null.
  const coming = new Map();
  const written = [];
  const extras = new Map();
  /** One texture's. Its label, from `promised` in game/src/look/photo.rs, says what belongs there. */
  async function fill(queue, texture, kind, names) {
    await Promise.all(names.map(async (name, z) => {
      const one = coming.get(name);
      // It's large, so it's given once.
      coming.delete(name);
      const picture = await one?.picture ?? await here(file(name), kind);
      write(queue, texture, z, picture, kind > 4);
    }));
  }
  return {
    add(name, kind, picture) { coming.set(name, { kind, picture }); },
    /** What the game gets for its file: only the name, if it's coming. Else it would unpack the file itself. */
    given: name => (coming.has(name) ? new TextEncoder().encode(`picture:${name}`) : file(name)),
    /** Its size, if it's coming as the game wants it. Else none, and the game makes it itself. */
    size: (name, kind) => Uint32Array.from(coming.get(name)?.kind === kind ? size(file(name)) : []),
    /** The game's own last layer for the texture with this label. */
    extra(label, data) { extras.set(label, data); },
    /** Every new texture comes by here. */
    made(queue, texture) {
      const [, kind, names] = /^late:(\d):(.+)$/.exec(texture.label) ?? [];
      if (!names) return;
      const all = names.split('|');
      const extra = extras.get(texture.label);
      if (extra) write(queue, texture, all.length, extra, kind > 4);
      extras.delete(texture.label);
      written.push(fill(queue, texture, Number(kind), all));
    },
    /** Once all that the game has made room for are on the card. */
    placed: () => Promise.all(written).then(() => coming.clear()),
  };
}
