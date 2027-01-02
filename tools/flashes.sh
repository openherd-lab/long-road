#!/usr/bin/env bash
# Drives the whole road, day, storm and night, and looks at every frame for flashes that could give
# somebody a seizure. What counts as one is in crates/flashes. Needs no graphics card, only a
# Vulkan driver such as Mesa's (mesa-vulkan-drivers).
#   tools/flashes.sh [the game, target/debug/long-detour if left out]
# PART=2/3 does every third drive, from the second on, so that three computers can share them.
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1
game=${1:-target/debug/long-detour}

miles=$(grep -c '::mile()' crates/road/src/miles/mod.rs)
# What can't flash by itself is left out: it takes most of the time. Shadows only get coarser: without
# them GitHub's software driver (Mesa 26.2.4) crashes after some seconds.
export LONG_DETOUR_TRY=map512,nomsaa,nograss,near35,noshafts,nobloom,fireworks

# Metres in one go, and the frames that takes: 24 metres and 30 frames a second.
piece=600
frames=$((piece * 30 / 24 + 40))

drives() {
    # The first lap, and the morning after it.
    for ((at = 6; at < miles * 1610 + 700; at += piece)); do
        echo "road-$at --at $at --speed 24 --frames $frames"
    done
    # What the road alone doesn't show. If yours flashes when something happens, add a line.
    echo "crash --at 760 --speed 24 --slide yes --frames 150"
    echo "hazard --at 3700 --crash car --after 8 --orbit 20,10,5 --frames 150"
    echo "bonnet --at 3700 --speed 24 --view bonnet --frames 300"
    # Into a car in the storm: lamps break, glass cracks, sparks fly, and the car may spin.
    echo "storm-crash --at 3700 --crash car --view bonnet --frames 210"
    echo "rail --at 300 --crash rail --frames 210"
    echo "lake --at 0 --crash lake --frames 240"
    # The same tree again in slow motion: the picture jumps to the roadside and back.
    echo "replay --at 300 --crash tree --after 5 --again 0 --frames 330"
    echo "photo --at 3700 --photo yes --frames 60"
    # On high the lake mirrors the shore, the sky and the fireworks: from the road, and from the boat.
    echo "mirror --at 5300 --speed 24 --quality high --frames 500"
    echo "boat --at 5925 --speed 0 --row 60,70,0 --weather 1,0,0,0 --quality high --frames 400"
}

one() {
    local said code
    said=$(timeout 900 "$0" --screenshot "$@" --flashes yes --size 96x54 2>&1)
    code=$?
    grep -E '^[a-z0-9-]+: at most' <<<"$said" && return
    # In one go, so that drives side by side don't mix their lines.
    echo "$1: nothing came out, the game ended with $code
$(tail -n 8 <<<"$said" | sed "s/^/    $1 said: /")"
}
export -f one

IFS=/ read -r part parts <<<"${PART:-1/1}"
[[ $part =~ ^[1-9][0-9]*$ && $parts =~ ^[1-9][0-9]*$ && $part -le $parts ]] || { echo "PART is like 2/3, not ${PART:-}" >&2; exit 1; }
mine=$(drives | awk -v part="$part" -v parts="$parts" 'NR % parts == part % parts')
[ -n "$mine" ] || { echo "Nothing to drive in part ${PART:-}" >&2; exit 1; }
out=$(xargs -P "${JOBS:-$(nproc)}" -L1 bash -c 'one "$@"' "$game" <<<"$mine")
sort -sV -t: -k1,1 <<<"$out"
# Three or more fail, and so does a drive that ended without an answer.
! grep -qvE ': at most [0-2] in a second' <<<"$out"
