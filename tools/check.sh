#!/usr/bin/env bash
# The checks every pull request has to pass, the same here and on GitHub.
#   tools/check.sh              the quick ones, one after the other
#   tools/check.sh spelling     one of them, or several
# A new check is a function that does it, and a line in `advice` that says what to do when it fails.
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1

# In order of how soon they answer.
QUICK=(spelling size unused format robot lint)

format() { cargo fmt --all --check; }
lint() { cargo clippy --locked --workspace --all-targets -- -D warnings; }
# Lines in a file, whatever it's written in.
size() {
    local limit=400 long
    long=$(git ls-files -co --exclude-standard '*.rs' '*.js' '*.mjs' '*.wesl' '*.wgsl' '*.html' '*.sh' |
        while read -r file; do
            [ -f "$file" ] && lines=$(wc -l <"$file") && [ "$lines" -gt $limit ] && echo "$file: $lines lines, $limit at most"
        done)
    # What a stranger reads first. How a part works is told on its page in docs/.
    [ "$(wc -w <README.md)" -le 900 ] || long="$long"$'\n'"README.md: more than 900 words; put it on a page in docs/"
    [ -z "$long" ] || { echo "$long"; return 1; }
}
unused() {
    local machete
    machete=$(command -v cargo-machete || fetch_machete) || return 1
    "$machete" .
}
robot() {
    cargo test --locked -p road -p car -p robot -p sound -p traffic -p flashes -p pictures -p coach -p unpack -- --nocapture || return 1
    local each
    for each in pacer quality frames compare card reuse been jump again looks share later lost late unpack pipelines; do
        node "web/$each.test.mjs" || return 1
    done
}
# The tests inside the game, in game/src. They draw nothing, but need the engine built.
game() { cargo test --locked -p long-detour; }
# Says how much the picture changed. A change isn't a fault; it only fails if there's no picture.
pictures() {
    tools/pictures.sh ${BASE:+"$BASE"} || return 1
    if [ -n "${GITHUB_STEP_SUMMARY:-}" ]; then
        {
            printf '### What this changes in the picture\n\n'
            cat target/pictures/table.md
            printf '\nBefore, after and the difference side by side: `pictures`, under Artifacts. A change is no fault; it is there to see whether it is the one you meant.\n'
        } >>"$GITHUB_STEP_SUMMARY"
    fi
}
# Trees are models near by and pictures further off. Draws the same woods with only the one and with only
# the other, by day and at night: they have to look alike, or one sees each tree change.
# The car stands: the blur at speed would count as a difference, and there is none to see in it.
trees() {
    local game=${CARGO_TARGET_DIR:-target}/debug/long-detour out=target/trees time kind
    cargo build --locked -p long-detour && mkdir -p "$out" && rm -f "$out"/*.png || return 1
    for time in 0 1; do
        for kind in 0 2; do
            LONG_DETOUR_TRY=branches$kind timeout 300 "$game" --screenshot "$PWD/$out/$time-$kind.png" --size 640x360 \
                --frames 8 --at 1500 --speed 0 --weather $time,0,0,0 >"$out/$time-$kind.txt" 2>&1 &
        done
        wait
        [ -s "$out/$time-0.png" ] && [ -s "$out/$time-2.png" ] || { tail -n 15 "$out/$time"-*.txt; return 1; }
        cargo run --locked -q -p pictures -- --alike "$out/$time-0.png" "$out/$time-2.png" 8 || return 1
    done
}
# The whole lap, frame by frame: about 20 minutes of processor time.
flashes() {
    cargo build --locked -p long-detour && tools/flashes.sh
}
# Four laps with nothing drawn, in under a minute: does the world stay as big as it was?
laps() {
    local said
    cargo build --locked -p long-detour || return 1
    said=$(cd game && timeout 600 "${CARGO_TARGET_DIR:-../target}/debug/long-detour" --laps 4 --at 6 2>&1)
    grep -E '^(Lap|Nothing|More)' <<<"$said"
    grep -q '^Nothing grows' <<<"$said" && return
    grep -q '^More' <<<"$said" || tail -n 8 <<<"$said"
    return 1
}
web() { web/build.sh && node web/shot.mjs web 320x180 6 quick; }
# Counts what a frame asks of the graphics card. Needs the build that `web` makes; with a build of
# main in target/main-dist it compares with that too.
speed() {
    node web/limits.test.mjs && node web/count.test.mjs && node web/speed.mjs dist target/main-dist
}
spelling() {
    local typos
    typos=$(command -v typos || fetch_typos) || return 1
    "$typos"
}

# What to do next. One or two sentences: what's wrong, and the command or file that helps.
advice() {
    case $1 in
    format) echo "The code isn't laid out as rustfmt does it. Run 'cargo fmt --all' and commit what it changed." ;;
    lint) echo "Clippy found something; above, each 'error' names the file and line, and mostly says what to write instead. The limits are in Cargo.toml and clippy.toml. Too long or too complex: move a part into a function or file of its own." ;;
    size) echo "A file is too long to keep in one's head; above is which. Move a part that stands on its own into a file beside it, as game/src/dents.rs does with game/src/dents/. Shorter lines or fewer comments don't help anybody." ;;
    unused) echo "A crate is in a Cargo.toml and nothing uses it. Take that line out, and run 'cargo check' so that Cargo.lock follows." ;;
    robot) echo "A test failed; look above for 'panicked' and 'FAILED'. They need no screen: 'cargo test -p road -p robot' says in which mile and at which metre something is wrong, and what helps, '-p car' how the car drives, '-p traffic' how the others get on." ;;
    game) echo "A test of the game failed; look above for 'panicked' and 'FAILED', which name the file and line. Run it alone with its name, or its file's: 'cargo test -p long-detour hitch'. If you changed on purpose what it checks, change the test too." ;;
    web) echo "It doesn't build for the browser, or doesn't run there; the last lines above say which. On GitHub, the pictures it took are under 'Artifacts' on the run's page. Here: 'web/build.sh', then 'node web/shot.mjs out', which also slides, turns the radio on and saves a picture." ;;
    speed) echo "A frame asks more of the graphics card than it did, or than there is room for; above is where, what of, and what usually helps. The goal is 60 frames a second at 1920x1080. If it's worth what it costs, raise that number in web/speed.json in the same pull request and say why. To compare here: 'git switch main && web/build.sh && cp -r dist target/main-dist', then switch back and run 'web/build.sh'." ;;
    pictures) echo "The game couldn't take one of its pictures; above is what it said, often a shader's error with its line. Take that one alone: 'cargo run -p long-detour -- --screenshot out.png --at 3860'. The places are listed in tools/pictures.sh." ;;
    trees) echo "A tree near by doesn't look like the same tree far away, so it changes as one drives past. target/trees has both: 0-0.png is by day with only the far pictures, 0-2.png with only the models; 1- is at night. If a plant's files in game/assets/plants changed, make all four again with tools/plant.py. If its light changed, both take it from game/src/look/crown.wesl." ;;
    flashes) echo "Something flashes three times or more within a second over a quarter of the picture, which can give some people a seizure. Above, the drives with 3 or more: the metre where it began and the second when it was worst. Let a big light come once and fade, wait longer before the next, or make it cover less of the picture: Storm::flash in game/src/storm.rs does the first. If a drive says 'nothing came out', the game stopped, and its last words are above." ;;
    laps) echo "The world gets bigger with every lap, so a long drive gets slower and at last runs out of memory; above is what there's more and more of. Whatever is made for a piece of road has to go when the car has passed it: keep_near in game/src/roadside.rs does that, with despawn(). A mesh or material goes by itself once nobody holds its handle. If it says the car is stuck, it can't drive the road there by itself." ;;
    spelling) echo "A word looks misspelt; above is where, and what it may be meant to be. Correct it, or if it's right, add it to typos.toml with what it means." ;;
    *) echo "Look above for the first error." ;;
    esac
}

fetch_typos() {
    local version=v1.53.0
    fetch typos "$version" "https://github.com/crate-ci/typos/releases/download/$version/typos-$version-MACHINE-unknown-linux-musl.tar.gz" \
        e9f7ad767336661a22b4977e929bdb8fef3d3d1ddb630e0cace651058e762681 \
        836dc050ba38f728ec8ed35ecb6d47d2959a8a6a9f22003c2dac0e08e605f7e6 ||
        { echo "Or install the spelling checker: cargo install typos-cli --locked" >&2; return 1; }
}
fetch_machete() {
    local version=v0.10.1
    fetch cargo-machete "$version" "https://github.com/bnjbvr/cargo-machete/releases/download/$version/cargo-machete-$version-MACHINE-unknown-linux-musl.tar.gz" \
        785d381985140ffa172246d82089adeb7f2eb9c774d961c48f77a4494023afb5 \
        32271da65eee1b52af60aad7ed34c0466d05b58988fbaeadda510bcef5765282 ||
        { echo "Or install it: cargo install cargo-machete --locked" >&2; return 1; }
}

# One small program, into target/ where nothing else is touched. Prints where it is.
#   fetch NAME VERSION URL SUM_X86_64 SUM_AARCH64
fetch() {
    local name=$1 version=$2 url=$3 machine sum place
    machine=$(uname -m)
    case "$(uname -s) $machine" in
    "Linux x86_64") sum=$4 ;;
    "Linux aarch64") sum=$5 ;;
    *) echo "There's no ready-made $name here for this computer." >&2; return 1 ;;
    esac
    place=target/$name-$version
    if [ ! -x "$place/$name" ]; then
        mkdir -p "$place"
        curl -sSfL --retry 5 --retry-all-errors -o "$place/it.tar.gz" "${url/MACHINE/$machine}" &&
            echo "$sum  $place/it.tar.gz" | sha256sum --check --quiet >&2 &&
            tar -xzf "$place/it.tar.gz" -C "$place" || return 1
        # Some have it in a folder.
        [ -x "$place/$name" ] || mv "$place"/*/"$name" "$place/" || return 1
    fi
    echo "$place/$name"
}

failed=()
for check in "${@:-${QUICK[@]}}"; do
    if ! declare -F "$check" >/dev/null || [[ $check == advice || $check == fetch* ]]; then
        echo "There's no check called '$check'. The quick ones: ${QUICK[*]}; and: game pictures trees flashes laps web speed" >&2
        exit 2
    fi
    echo "== $check"
    "$check" && continue
    failed+=("$check")
    printf '\n%s failed. What to do next:\n%s\nThe same check on your computer: tools/check.sh %s\n\n' "$check" "$(advice "$check")" "$check"
    # GitHub shows the first on the pull request, and the second on the run's page.
    if [ -n "${GITHUB_ACTIONS:-}" ]; then
        echo "::error title=$check failed: what to do next::$(advice "$check") The same check on your computer: tools/check.sh $check"
        printf '### %s failed\n\n%s\n\nThe same check on your computer: `tools/check.sh %s`\n' "$check" "$(advice "$check")" "$check" >>"$GITHUB_STEP_SUMMARY"
    fi
done
[ ${#failed[@]} -eq 0 ] && echo "All good." || { echo "Failed: ${failed[*]}"; exit 1; }
