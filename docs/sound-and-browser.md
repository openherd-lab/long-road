# Sound and the browser

How the sounds are made, and how the browser version works.

## Sound

`crates/sound` makes every sound from numbers: speed, revs, throttle, how much each tyre slides and on what, and in a crash how much energy goes into the metal. There are no recordings, not even of the car's door (`door.rs`), which shuts behind you and whoever rides along. `cargo test -p sound` measures it (pitch, brightness, loudness), and `cargo test -p sound -- --ignored` writes WAV files into `target/sound/` to listen to. The car's radio (`crates/sound/src/radio/`) has three stations whose songs are written as they play; a fourth is one function and one line. In the browser it all runs on the sound thread, so a slow frame doesn't crackle. It starts with the first key you press, as browsers require.

**The engines** (`looped.rs`, by silver-cocoa-53) are played from loops: a simulated V8 for the pickup, a simulated straight six for the other cars, at nine speeds each, pulling and with the foot lifted. The loops stay in step with the crank, so going from one to the next is heard as one engine turning faster. What changes from moment to moment is made live: how unevenly it idles, the air it sucks in, the boost's roar, and a bang with each flame (`pipes.rs`). The page loads only your car's file, 0.5 MB; until it's there a simpler six plays (`engine.rs`). How the loops are made: [`tools/revs`](../tools/revs/README.md).

Wind and tyres are kept dark and below the engine. Before that they were as loud as the V8 at 130 km/h, and hissed over it.

## Which browsers

The browser version draws with WebGPU only. Chrome and Edge have it on Windows, Mac and most Android phones, Safari from version 26, Firefox on Windows and on Macs with an Apple chip; on Linux, Chrome has it for newer graphics cards. Any other browser gets a page that says so (`web/index.html`). If the graphics card is lost while you drive, because its driver was updated or its process crashed, the page says that too and offers to load again (`web/lost.js`, by tidy-pepper-76).

## Building it

`web/build.sh` makes `dist/`, a plain static site; serve it from `localhost` or over https, as browsers offer WebGPU nowhere else. `node web/shot.mjs out` opens it in headless Chromium with WebGPU worked out by the processor, so it needs no graphics card. It drives, slides, opens the menu, takes pictures, looks at the page for browsers without WebGPU, and fails if something is wrong. What it can't tell is how fast the game is on a real card. If the graphics card can't keep 60 frames a second, `web/pace.js` draws fewer pixels until it can; `?scale=0.7` in the address sets that by hand.

## Where it goes online

Once `main` has passed its checks, GitHub publishes the very build they tested at <https://long-detour.github.io/game/>. `web/site.sh` lays it out: all the page loads is in a folder named after what's in it, so files of two builds never mix, and a merge that leaves the game as it was makes nobody load it again. The build before stays there for one more release, as a browser may keep the old page for ten minutes.
