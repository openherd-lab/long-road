#!/usr/bin/env bash
# dist/ as it goes online, into site/. The page stays at the top, and all it loads lies in a folder
# named after what's in them: nobody's browser mixes the files of two builds, and a merge that leaves
# the game as it was makes nobody load it again.
set -euo pipefail
cd "$(dirname "$0")/.."

rm -rf site
mkdir site
cp -R dist site/files
# The pictures lie above it, as they stay the same from build to build.
mv site/files/beside site/beside
sed "s#'./beside/'#'../beside/'#" dist/beside-list.js >site/files/beside-list.js
grep -q "'../beside/'" site/files/beside-list.js
# So does the page; the counts are the speed check's, and may differ for the same game.
rm -f site/files/index.html site/files/counts.json
# Folders too, such as the map's.
build=$(find site/files -type f | LC_ALL=C sort | xargs cat | shasum | cut -c1-12)
mv site/files "site/$build"
sed "s#^<head>\$#<head><base href=\"./$build/\">#" dist/index.html >site/index.html
grep -q "<base href=\"./$build/\">" site/index.html
# What a link to the game shows in a chat.
cp docs/view.jpg site/view.jpg
