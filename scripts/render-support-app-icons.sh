#!/usr/bin/env bash
# Renders the support app's icons into packages/support-app/public, with
# librsvg (`rsvg-convert`), from the icon of assets/, which the app's favicon
# copies:
# - apple-touch-icon.png, 180 pixels on the ink, whose corners iOS rounds;
# - icon-192.png and icon-512.png, the rounded icon that Android installs;
# - icon-maskable-512.png, for the launchers that cut an icon to their own
#   shape: the padded icon's mark, which lies within the safe zone, the centred
#   circle of 80% of the icon's width, on the ink to the edges.
set -euo pipefail
cd "$(dirname "$0")/.."

INK="#14161A"
OUTPUT="packages/support-app/public"

work_directory=$(mktemp -d)
trap 'rm -rf "$work_directory"' EXIT

cp assets/cyrano-icon-small.svg "$OUTPUT/favicon.svg"
rsvg-convert -w 180 -h 180 -b "$INK" assets/cyrano-icon-small.svg -o "$OUTPUT/apple-touch-icon.png"
rsvg-convert -w 192 -h 192 assets/cyrano-icon-small.svg -o "$OUTPUT/icon-192.png"
rsvg-convert -w 512 -h 512 assets/cyrano-icon-small.svg -o "$OUTPUT/icon-512.png"

sed "s|<rect [^>]*/>|<rect width=\"1024\" height=\"1024\" fill=\"$INK\"/>|" \
    assets/cyrano-icon.svg > "$work_directory/maskable.svg"
rsvg-convert -w 512 -h 512 "$work_directory/maskable.svg" -o "$OUTPUT/icon-maskable-512.png"
