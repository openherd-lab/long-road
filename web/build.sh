#!/usr/bin/env bash
# Builds the web version into dist/. Serve that folder with any static server.
# Needs: rustup target wasm32-unknown-unknown. Fetches wasm-bindgen and
# wasm-opt into target/web-tools the first time.
set -euo pipefail
cd "$(dirname "$0")/.."

BINARYEN=version_133
BINDGEN=$(awk '/^name = "wasm-bindgen"$/ { getline; gsub(/[^0-9.]/, ""); print; exit }' Cargo.lock)
tools=$PWD/target/web-tools
mkdir -p "$tools"

case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) bindgen_host=x86_64-unknown-linux-musl; binaryen_host=x86_64-linux ;;
  Linux-aarch64) bindgen_host=aarch64-unknown-linux-musl; binaryen_host=aarch64-linux ;;
  Darwin-arm64) bindgen_host=aarch64-apple-darwin; binaryen_host=arm64-macos ;;
  Darwin-x86_64) bindgen_host=x86_64-apple-darwin; binaryen_host=x86_64-macos ;;
  *) echo "No prebuilt web tools for this system" >&2; exit 1 ;;
esac

bindgen=$tools/wasm-bindgen-$BINDGEN-$bindgen_host/wasm-bindgen
if [ ! -x "$bindgen" ]; then
  curl -fsSL --retry 5 "https://github.com/wasm-bindgen/wasm-bindgen/releases/download/$BINDGEN/wasm-bindgen-$BINDGEN-$bindgen_host.tar.gz" | tar xz -C "$tools"
fi
wasm_opt=$tools/binaryen-$BINARYEN/bin/wasm-opt
if [ ! -x "$wasm_opt" ]; then
  curl -fsSL --retry 5 "https://github.com/WebAssembly/binaryen/releases/download/$BINARYEN/binaryen-$BINARYEN-$binaryen_host.tar.gz" | tar xz -C "$tools"
fi

cargo build --profile web --target wasm32-unknown-unknown -p long-detour -p sound
# With vector instructions: every browser that has WebGPU has them, and squeezing takes a quarter less time.
cargo rustc --profile web --target wasm32-unknown-unknown -p unpack --lib -- -C target-feature=+simd128
out=${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/web
rm -rf dist
mkdir dist
"$bindgen" --target web --no-typescript --out-dir dist --out-name game \
  "$out/long-detour.wasm"
# Only what Rust emits by default: --all-features also turns on what browsers don't have yet.
"$wasm_opt" -O2 --enable-bulk-memory --enable-bulk-memory-opt --enable-nontrapping-float-to-int \
  --enable-sign-ext --enable-mutable-globals --enable-reference-types --enable-multivalue \
  --enable-call-indirect-overlong ${NAMES:+-g} -o dist/game.wasm dist/game_bg.wasm
mv dist/game.wasm dist/game_bg.wasm
cp web/index.html web/icon.svg web/beside.js web/later.js web/lost.js web/late.js web/unpack.js web/again.js web/quality.js web/front.js web/front.css web/moves.js web/screens.js web/parts.js web/cars.js web/menu.js web/map.js web/jump.js web/land.js web/been.js web/names.js web/pace.js web/pacer.js web/share.js web/pipelines.js web/reuse.js web/smooth.js web/frames.js web/card.js web/meter.js web/bench.js web/scenes.js web/sound.js web/keep.js web/looks.js web/rumble.js web/touch.js web/words.js web/sound-worklet.js "$out/sound.wasm" "$out/unpack.wasm" crates/sound/revs/*.revs dist/
miles=$(find crates/road/src/miles -name 'mile_*.rs' | wc -l | tr -d ' ')
sed -i.bak "s/MILES = 3;/MILES = $miles;/" dist/scenes.js && rm dist/scenes.js.bak
size=$(wc -c < dist/game_bg.wasm)
# What the map is drawn from. Only who opens it loads it.
mkdir dist/map
cargo run --release --locked -p road --example atlas -- dist/map
gzip -9n dist/map/land.bin dist/map/world.json
# What the page loads before the game starts, with its size and what's in it: see beside.js.
mkdir dist/beside
{
  echo "export const WHERE = './beside/';"
  echo "export const FILES = {"
  echo "  'game_bg.wasm': ['game_bg.wasm', $size, '$(shasum <dist/game_bg.wasm | cut -c1-12)'],"
  (cd game/assets && find . -type f ! -name '.*' | LC_ALL=C sort) | while read -r file; do
    file=${file#./}
    hash=$(shasum <"game/assets/$file" | cut -c1-12)
    beside=$hash-$(basename "$file")
    case $file in
      # Packed already.
      *.webp) cp "game/assets/$file" "dist/beside/$beside" ;;
      # Servers pack only what they know. No name and no date in it: the same file every time.
      *) beside=$beside.gz && gzip -9nc "game/assets/$file" >"dist/beside/$beside" ;;
    esac
    echo "  '$file': ['$beside', $(wc -c <"dist/beside/$beside" | tr -d ' '), '$hash'],"
  done
  echo "};"
} >dist/beside-list.js
echo "dist/: $((size / 1024 / 1024)) MB of wasm, $(gzip -c dist/game_bg.wasm | wc -c | awk '{ printf "%.1f", $1 / 1048576 }') MB gzipped, and $(cat dist/beside/* | wc -c | awk '{ printf "%.1f", $1 / 1048576 }') MB beside it"
