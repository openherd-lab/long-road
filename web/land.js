// The land as the map shows it, painted once from heights, woods and water:
// crates/road/examples/atlas.rs has worked them out from the miles themselves.

const load = async file => {
  const answer = await fetch(new URL(`./map/${file}.gz`, import.meta.url));
  if (!answer.ok) throw new Error(`${file}: ${answer.status}`);
  return new Response(answer.body.pipeThrough(new DecompressionStream('gzip')));
};

/** Roads, places and the three layers of the land, a number for each cell. */
export async function world() {
  const [words, bytes] = await Promise.all([
    load('world.json').then(answer => answer.json()),
    load('land.bin').then(answer => answer.arrayBuffer()),
  ]);
  const [wide, deep] = words.size;
  const view = new DataView(bytes);
  const [high, woods, dry] = [0, 1, 2].map(() => new Float32Array(wide * deep));
  for (let j = 0, at = 0; j < deep; j++) {
    let [y, trees, out] = [0, 0, 0];
    for (let i = 0; i < wide; i++, at++) {
      y = (y + view.getInt16(at * 4, true)) << 16 >> 16;
      trees = (trees + view.getUint8(at * 4 + 2)) & 255;
      high[at] = y / 10;
      woods[at] = trees / 255;
      dry[at] = out = (out + view.getUint8(at * 4 + 3)) & 255;
    }
  }
  return { ...words, layers: { high, woods, dry } };
}

/** So many pixels along each side of a cell. */
const FINE = 3;
const [SAND, ROCK, WOOD, WATER] = [[222, 214, 184], [186, 186, 166], [112, 143, 104], [126, 166, 180]];
const clamp = (v, low, high) => Math.min(high, Math.max(low, v));

/**
 * A canvas with all of the land. `sun` is where the light comes from, as x and z in the world: on paper
 * it's always from the top left, whichever way the map is turned.
 */
export function paint({ size: [wide, deep], cell, layers: { high, woods, dry } }, sun) {
  // How light each cell is, so that it changes softly from one to the next.
  const lit = high.map((_, at) => {
    const i = at % wide;
    const [left, right, above, below] = [i ? 1 : 0, i < wide - 1 ? 1 : 0, at >= wide ? wide : 0, at < wide * (deep - 1) ? wide : 0];
    const dx = (high[at + right] - high[at - left]) / (cell * (left + right));
    const dz = (high[at + below] - high[at - above]) / (cell * (above && below ? 2 : 1));
    return clamp(1 - (dx * sun[0] + dz * sun[1]) * 0.75, 0.6, 1.16);
  });
  const canvas = document.createElement('canvas');
  const [W, H] = [(wide - 1) * FINE, (deep - 1) * FINE];
  Object.assign(canvas, { width: W, height: H });
  const draw = canvas.getContext('2d');
  const image = draw.createImageData(W, H);
  const out = image.data;
  const rowOf = (v, layer, to) => {
    const j = Math.min(deep - 2, Math.floor(v / FINE));
    const t = v / FINE - j;
    for (let u = 0; u <= W; u++) {
      const i = Math.min(wide - 2, Math.floor(u / FINE));
      const s = u / FINE - i;
      const at = j * wide + i;
      to[u] = (layer[at] * (1 - s) + layer[at + 1] * s) * (1 - t) + (layer[at + wide] * (1 - s) + layer[at + wide + 1] * s) * t;
    }
    return to;
  };
  const row = () => new Float32Array(W + 1);
  let [now, next] = [rowOf(0, high, row()), row()];
  const [trees, shore, sunny] = [row(), row(), row()];
  for (let v = 0; v < H; v++) {
    rowOf(v + 1, high, next);
    rowOf(v, woods, trees);
    rowOf(v, dry, shore);
    rowOf(v, lit, sunny);
    for (let u = 0; u < W; u++) {
      const y = now[u];
      let light = sunny[u];
      // A line every 10 m up, and a darker one every 50.
      const line = Math.floor(y / 10);
      if (line !== Math.floor(now[u + 1] / 10) || line !== Math.floor(next[u] / 10)) light *= line % 5 ? 0.95 : 0.88;
      const rock = clamp(y / 190, 0, 1);
      const wood = Math.min(1, trees[u] * 1.3) * 0.62;
      const water = clamp(128.5 - shore[u], 0, 1);
      // Where it ends it fades, and has no edge.
      const edge = Math.min(u, v, W - 1 - u, H - 1 - v) / (30 * FINE);
      const at = (v * W + u) * 4;
      for (let k = 0; k < 3; k++) {
        const ground = SAND[k] + (ROCK[k] - SAND[k]) * rock;
        const land = (ground + (WOOD[k] - ground) * wood) * light;
        out[at + k] = land + (WATER[k] - land) * water;
      }
      out[at + 3] = 255 * clamp(edge, 0, 1);
    }
    [now, next] = [next, now];
  }
  draw.putImageData(image, 0, 0);
  return canvas;
}
