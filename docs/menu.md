# The title screen and the menu

The game opens on the car in the low sun, with the camera going slowly to and fro beside it. **Drive** lets the camera fly behind the car, and you're on the road; W, the up arrow or the right trigger do the same. On the way **Esc** (Start on a gamepad, Menu on a phone) opens the same menu, and the game stands still until you drive on.

| | |
| --- | --- |
| Race track | a lap in the rain with the race car; there the entry leads back to the long road |
| Map | the land, the roads, what you've driven of them and where you are; `M` goes there at once. Only with `?try=world` so far |
| Choose a car | which one you drive, with four numbers; drag to look at it from all sides |
| Light | morning, after rain, rain, dusk or night for the whole drive, or as it comes; not on the race track, which has its own day |
| Settings | the picture, the sound, the full screen. `O` goes there at once |
| Keys | for a keyboard, a gamepad and thumbs |
| Who made this | with links to where it's made |

It works with a mouse, the arrow keys and Enter, a gamepad and a finger. For whoever has asked their computer for less motion, nothing moves by itself.

## How it works

The menu is page, not game: `web/front.js` has the states and what each key does there, `web/screens.js` what's behind each entry, `web/front.css` the looks. So you can change it without building the game: make one build, then copy your files from `web/` into `dist/`.

The game asks the page in every frame where the player is and does its part in `game/src/front.rs`: the car waits, time stops, the light becomes what was chosen. `game/src/front/glide.rs` is the camera beside the car, and lights the side it sees. Afterwards the driving camera is back where it would have been, and nothing of it is left.

Addresses with `?at=`, `?auto`, `?bench`, `?smooth`, `?crash=` or `?place=track` go onto the road at once, without the title. `?menu=light` opens that page of the menu, which helps with pictures, and `?light=rain` has that light from the start.

## The map

Nobody draws it. `crates/road/examples/atlas.rs` works it out from the miles while the game is built: heights, water, woods and roads. So a new mile, a wood or a lake is on it by itself. `web/land.js` paints the land, `web/map.js` has the roads and places on it.

The part you've driven is yellow (`web/been.js` keeps it in the browser). You can jump to any place you've been to, and to the race track from the start: click it, on a phone tap it twice. `web/jump.js` makes the picture dark meanwhile, and `game/src/jump.rs` puts the car there.

- **A place on it:** in `places` in `atlas.rs`. What stands beside the road by its kind, as the lighthouse does, takes one line.
- **To look at it:** `?try=world&menu=map`. `?try=world&jump=side,1500` jumps right after the start, to a road (`long`, `side`, `lap`) and so many metres along it.

## Add to it

- **An entry:** a line in `SCREENS` in `web/screens.js`, with a function that fills its page. Anything with `data-stop` can be reached with the arrow keys. `row` in `web/parts.js` makes a line with a few things to choose from.
- **A light:** a line in `LIGHTS` in `web/screens.js`: a name, and how far night, cloud and wet are, from 0 to 1, and then how dull the day is: 1 is an even grey without a sun.
- **A car:** an entry in `CARS` in `web/cars.js`, by the name it has in `?car=`. The first is the one everybody starts with. Whoever takes another one has it the next time too, on the long road and on the race track each its own; the game starts again for it.
- **A key:** in `KEYS` in `web/screens.js`, and in [all the keys](keys.md).
- **Your name:** in `MADE` in `web/screens.js`. What comes from elsewhere goes into `THEIRS` if its licence asks for a credit, and into [where the pictures come from](sources.md) always.

The name on the title screen is drawn for this game, as lines in `web/index.html`. The road under it shows how much has loaded.

## Words over the picture

In the browser the page writes the game's own words too (the speed, hints, the photo panel): `game/src/page_words.rs` tells `web/words.js` what and where. So they have all the pixels the screen has, while the picture may have fewer. You don't do anything for it: whatever you make of Bevy's `Text` and `BackgroundColor` gets there by itself. Images and borders don't yet. Natively Bevy draws them. tidy-pepper-76 made it.
