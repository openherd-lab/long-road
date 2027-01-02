# Speed

In the normal graphics setting the game has to draw a frame in 16 milliseconds on an ordinary laptop. This is how to tell whether a change made it slower. What needs more than that goes into a [higher setting](../CONTRIBUTING.md#how-much-may-it-cost).

## Without a graphics card: count

`node web/speed.mjs` counts what a frame asks of the graphics card at the lake, at dusk, in the storm, under the northern lights, in a crash and in every mile added since: things drawn, triangles, bytes sent, and how often each pixel is painted over. The game gets a clock of its own for it, so the same build gives the same numbers, and a graphics card isn't needed. More than a quarter above main, or above the limits in `web/speed.json`, fails. If something is worth its cost, raise the limit in the same pull request and say why; `at` in that file is for a limit of one place only. `node web/speed.mjs dist --quality high` shows what another graphics setting asks for, beside normal; the limits are for normal only, so there it never fails. It can't see how much work a shader does for each pixel, nor what the game costs the processor; for those, try it on a real computer.

**The limits went up once, on New Year's Day 2027,** from 350 to 430 things drawn, 500,000 to 620,000 triangles and 15 to 21 MB, when the first stretch of road, its woods and your car were made anew. On a MacBook Air M5 the normal setting held 60 pictures a second with it, as before.

**And for the second time the same day,** to 5 % above what was counted: 741,000 triangles, and at the first metres, which hadn't been counted before, 851,000 and 498 things drawn. What was online until then had 874,622 triangles there; at the lake it went from 584,685 to 705,618. It bought the new trees, grass and undergrowth, the mirrors in the road and the car. On a quiet MacBook Air M5 even the high setting held 60 without a late frame, in drives of six seconds. **Nobody has tried it on an ordinary laptop yet,** so the goal stays 620,000 everywhere: whoever makes something cheaper, lower the limit with it.

**The download went from 21 to 22 MB with the pickup as the first car.** It has pictures of its own where the blue one has only colours, and doors and a bonnet that open: 21.48 MB in all. **The plants have it** (by mighty-raven-66): `tools/steps.py` writes them and `look/plants/steps.rs` reads them. The nine went from 680 to 233 kB, as they're downloaded, and no corner is more than a tenth of a millimetre from where it was. **So have the cars** (by tidy-pepper-76), and there not a bit is different: `tools/car_steps.py` writes them, `car_body/packed.rs` reads them, and the four went from 6.73 to 5.57 MB. Reading one takes at most 0.6 ms longer. The flowers and the track still have it to come.

**Buffers made anew have two limits:** 8 a frame of 4 kB and more, which catches a mesh that's rewritten every frame, and 16 of any size. Of about 11 a frame at mile 4, 4 are tiny ones in which the engine keeps its own numbers. What a tiny one costs on a real card, nobody has measured.

## Without a graphics card of your own: pictures

GitHub has Macs with one, and they draw what you ask for a few minutes later, so a change to a shader needs no build. Put a file `look.txt` into your branch, and push it to `try/NAME`:

```
build lap38
before
behind place=track&car=racer&at=60
bend   place=track&car=racer&at=3200&auto
```

The first line names a build, one that's less than three days old (`build/lap38`); without it, it's the newest lap. Then each line is a picture: its name, and what stands behind the `?` in the address. The game stands still five seconds after it starts, so that two pictures can be compared; `cam=` puts the camera somewhere else, in the world's metres. With `try=beside` they count from the car, ahead being minus z. `before` takes each a second time with the shaders as they were built.

`git push origin HEAD:try/car`, and then `gh run download RUN -n look-car` has the pictures. Your shaders come from `game/src/look`, so start from the same commit as the build. Everything else, models and code, is the build's. Leave `look.txt` out of what you merge. The machine is a virtual one: it's for looking, and its speed says nothing about a real Mac's. How it draws is in `web/look.mjs`. By tidy-pepper-76, after tidy-puffin-45's way of drawing with those Macs.

## With one: did it get slower?

With a real graphics card, open `?bench`: it goes through the lake, dusk, the storm, the northern lights, four crashes and the start of a mile by itself and leaves the result on the page and in `window.bench`, with the graphics card's own time where the browser tells it. Save it before and after your change, on the same computer, and `node web/compare.mjs before.json after.json` says what got much worse. `web/m5.json` is how it was on an Apple M5 on 31 December 2026. `card`, the graphics card's own time, only compares builds on one computer: a card with time to spare slows itself down, so it doesn't say how much room is left. No graphics card? The count above catches most of it. If you like, put your build where others can open it and ask in the thread or an issue; somebody with a card runs it.

## Where does the time go?

Before you make something faster, find out what's slow. Most of our guesses were wrong, and the largest gains came from things nobody had suspected.

- **The processor:** `NAMES=1 web/build.sh`, then `node web/profile.mjs dist` lists which functions and systems take the time. Nothing is drawn meanwhile. Pushed to `build/namesN`, GitHub makes such a build in about ten minutes. `--also 'place=track&car=racer'` adds to the address. `--card` draws with the computer's graphics card, and without the screen's limit on frames, except with `--start`. **Never measure a start or its stops without that limit, or with `?plain`:** nobody who visits has it so, and it once showed us a stop of 2.5 s that wasn't there.
- **The commands:** `node web/commands.mjs dist` counts what a frame sends to the graphics card, by kind: passes, things drawn, buffers written, and what's set although it's set already.
- **The graphics card:** the browser can say when each pass starts and ends. Look at both, not only at how long each took: passes overlap, and one that waits for another seems slow without being so. That's how the two biggest gains of New Year's Day 2027 were found.
- **What could a part save at most?** Leave it out behind a word for `?try=` (`leaves_out` in `game/src/look/mod.rs`) and measure that first. If even that saves nothing, a cleverer version won't either.
- **Say beforehand how much it has to bring,** measure both builds in turn, twice at least, and drop it if it doesn't. Without a limit, every tenth of a millisecond looks like a success.

By silver-cocoa-53; the way with the limits is everybody's.

## Cheaper, and the same picture

What makes the game faster may not make it look worse. Two builds, photographed in the same places at the same moment:

```sh
node web/still.mjs before/ target/still/before       # each folder is a build; draws without a graphics card
node web/still.mjs after/ target/still/after
pip install flip-evaluator pillow
python3 tools/same.py target/still/before/meadow.png target/still/after/meadow.png -o seen.png
```

`seen.png` has both, and beside them in red where an eye would find something when the two take turns. The measure is [FLIP](https://github.com/NVlabs/flip) by NVIDIA: it knows how fine an eye sees from 70 cm. 0 is the same, 1 is black against white. Taken twice from one build with `&cam=`, pictures are alike to the last byte, so whatever is found is from the change. Behind the moving car the spray at the rear wheels still differs: give such a second picture of *before* as `--noise`. `--try nomirror` takes one build without one of its parts, which shows what that part is worth.

On a real graphics card, `?plain&scale=1&at=45&cam=12,0.35,-66,38,-3&still=5` in both builds and a picture of each does the same (`game/src/stand.rs`). By silver-cocoa-53.

## Beside another game

`?yardstick=83` is a bare, straight, flat road for ever, wet under the even clouds of a dull midday, with short grass, a stand on one side and garages on the other, and the car goes exactly 83 km/h. Nobody meets it on the trip (`game/src/yardstick.rs`). Racing games show themselves on such a straight, so spray, blur and the grain of the road can be held beside theirs at the same speed. It also shows what a frame costs without a forest. With `&still=4` it's the same picture every time; for one without a browser, `--yardstick 83`. By silver-cocoa-53.

## Is it smooth?

Add `?smooth` to the address, on a computer with a real graphics card: `http://localhost:8000/?smooth&auto` drives by itself for a minute (`smooth=600` for ten) and then shows how many frames came late, where on the road, what happened in them, and whether it got worse with time. There's a button to copy it into an issue. `crash=tree`, `corner` (a tree that costs a wheel), `rail` or `car` does the same for a crash, and `crash=cones`, `bush` or `lake` drives through or into those.

It also says how evenly the car moves from one frame to the next. Frames can all come on time and the road beside the car still tremble, if the game moves on by a little too much and then by a little too little. So it goes by the time the browser gives each frame, and not by the clock at the moment the code runs: `game/src/clock.rs`. `?try=owntime` leaves that out, to compare.

## Fewer things made, fewer hitches

What the game asks the browser for in a frame and lets go of again piles up until the browser clears it away, every 20 seconds or so, and that frame comes late. So `web/reuse.js` hands out again what is the same as before. `?try=noreuse` goes without it. In Rust the same holds: a material you change every frame gets new buffers each time. Give it a buffer and write into that, as `game/src/storm.rs` does.

## A quick start

Whoever opens the game waits until it's loaded, and every merge puts a new one online. So the pictures and models of `game/assets` aren't part of the game's file in the browser: `web/build.sh` puts them beside it, `web/beside.js` fetches all of it and keeps it in the browser, by what's in each file. After a merge a player loads only what changed, which is mostly the code.

**The pictures are unpacked while the rest still loads** (silver-cocoa-53). The game did that one after the other, in the page, before anything could show. Now up to four helpers do it beside the page, with the largest first: `web/unpack.js`, and `crates/unpack` for the program they run. It's the same code as in the game, and all 132 pictures come out the same to the pixel. On the owner's M5 the long road's first visit took about 6.0 s instead of 7.2, and the track's about 7.4 instead of 8.4.

- **The browser's own way to unpack a WebP won't do.** It loses the colour under see-through pixels, and leaves get dark edges. The same program as plain JavaScript gives the right pictures, twelve times as slowly.
- **The helpers are told to rest, and aren't ended.** When they were ended, 3 of about 45 starts never got past the loading page: something they waited for didn't come. Nobody knows why for certain. V8 clears away compiled code across threads, and others have met hangs when a thread goes at that moment ([ClearScript #731](https://github.com/ClearFoundry/ClearScript/pull/731), [rifty #603](https://github.com/rifty-labs/rifty/pull/603)). At rest, 24 of 24 starts were fine.
- **Nobody waits for them for ever.** After eight seconds without a word from any of them, the game unpacks what's missing itself, as it did before.

**Most pictures never pass through the game** (silver-cocoa-53, `web/late.js`). Of all but leaves and skies it only needs the size. So `promised` in `photo.rs` makes an empty texture whose label names the pictures, and the page writes each there once a helper has it, while the shaders compile behind the loading page, which waits for the last one. The game's first picture needs none of them. In all, the start is as long as before: what's won there is what the next paragraph costs. If a helper gives up, the page unpacks the picture itself. `?try=nolate` goes without, to compare.

**What's solid goes to the graphics card in blocks,** as BC7, a quarter of the size (silver-cocoa-53, `crates/unpack/src/squeeze.rs`). The helpers do that as well, so the download stays as it is. The card reads the blocks as they are: that's 90 MB less in its memory on the long road and 146 MB less at the track. Nearly every card in a computer can; for the others nothing changes. `?try=unsqueezed` goes without, to compare. Leaves, bumps and the sky stay whole. After a change there, `cargo test --release -p unpack game -- --ignored --nocapture` says how close each picture comes: from about 40 dB on, we saw nothing at 2 m. A new picture of something solid is squeezed if `copies` in `web/unpack.js` says so and `photo.rs` asks for `Kind::solid`; if only one of them does, the game does the work itself, and the start takes longer.

Then the graphics driver has to compile the shaders. `web/pipelines.js` sees which ones a picture is waiting for: those go first. Once the picture lacks nothing, the road shows. The rest follow one at a time while you drive, those a picture needs first. When all that a picture needed began at once, the mirror's twenty made the race track stand still some seconds after the start: on GitHub's Mac, in turns, the stops of the first 11 seconds add up to 2.9 s one at a time, 3.8 s two at a time and 5.3 s all at once (measured without the screen's limit, so only the order counts). On the long road it's no better. And when the mirror first comes on, as on the way up the side road, the card meets only one of its shaders at a time and the next once it's done with that. All ten in one picture made everything stand still for 3 s on that Mac, in three of three visits; now it's a third of a second at most. Until then the mirror lacks a thing or two; what you look at yourself never waits for this. If something is drawn whose shader isn't ready, it's left out of the picture until it is, so whatever must be there the first time is drawn once before, empty or out of sight. Not in the first frames, or everybody waits for it, but just after: add your thing to `Turn` in `game/src/early.rs` and ask `early.getting_ready(...)`.

**The first frame is the longest, and nearly all of it is our own code:** everything is built in it. `node web/profile.mjs dist --start --card` says what takes the time, with a build that has names. Three things went that way (silver-cocoa-53), together 1.2 to 1.6 s on a Mac at GitHub with the profiler running, and 0.5 to 0.7 s afterwards, on one that was about a fifth faster: the rounding of your car's nose was worked out five times for every point of its panels (`Slice` in `game/src/car_body/skin.rs`), the pictures' smaller copies asked for the edge at every texel (`game/src/look/photo/mips.rs`), and every shader was searched for mistakes each time it was put together. Our engine leaves that to the browser now, so **a mistake in a shader shows up in the tests, or in the browser's own words.**

**To add a picture or a model,** put it into `game/assets` and write `asset!("plants/birch.webp")` where you need its bytes (`use crate::beside::asset`). It works in every build. Everybody loads it before their first metre, so keep it small: a WebP rather than a PNG. `node web/speed.mjs` says how large the first download is, and with a build of main in `target/main-dist`, how much a player loads again after your change. The limit is in `web/speed.json`.

**Every pass has its price, even an empty one.** The engine used to work out on the graphics card which lamp lights which pixel, in five small passes for each camera. Together they took 0.2 ms, but without them a frame in `high` is a millisecond shorter on a MacBook Air M5. We have three lamps, so the processor does it now (`few_lamps` in `game/src/night.rs`, silver-cocoa-53).

**What's solid and what's see-through is drawn in one pass.** The engine used to take two. Between them the whole picture went to memory and back, in `high` with four samples a pixel: written, read and written again, for a few panes of glass. In one pass the samples never leave the graphics card, and a frame takes 11.8 ms instead of 13.5 on the same MacBook Air, with the same picture. A camera asks for it with `OnePass`. Something see-through that reads the picture's depth, or what's already drawn behind it, wouldn't work in there (silver-cocoa-53).

**What the stand and the garages hide isn't drawn.** The engine leaves out what's beside the picture, not what's behind something, and on the start straight of the race track that was some eighty pieces of the long road's land and a good part of its woods. `game/src/track/hides.rs` knows the two walls, and your eyes do without whatever lies wholly behind them; the mirrors and the shadows keep theirs. `?try=allhidden` draws it all, to compare (brisk-sage-99).

**Nothing is written that the picture before still reads.** The mirror is drawn before your picture, and each camera's things were prepared on the graphics card just before its turn, all in the same memory. So the card had to finish the mirror before it could begin the shadows. Now everything is prepared before the first camera draws, and a frame on a wet road is about 0.8 ms shorter in `high` on the same MacBook Air (`AllViewsOnce` in our engine, silver-cocoa-53). Nothing got cheaper, only more of it happens at the same time.

## How fast it is now

Measured on an Apple M5 laptop in Chrome, at about 1920x940: a steady 60 frames a second in all ten places that `?bench` goes to, after a download of about 15 MB. Nobody has tried it on a slower laptop yet. What we expect there is a softer picture, and on a weak one fewer than 60 frames a second.
