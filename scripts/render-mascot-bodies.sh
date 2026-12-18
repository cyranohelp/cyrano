#!/usr/bin/env bash
# Renders the mascot's body in each of his expressions, and the body that they
# share, from
# assets/cyrano-mascot.svg (smiling), assets/cyrano-mascot-neutral.svg and
# assets/cyrano-mascot-worried.svg, into assets/icons/cyrano-mascot-548.png,
# cyrano-mascot-neutral-548.png and cyrano-mascot-worried-548.png, with
# librsvg (`rsvg-convert`).
#
# Each is 548 pixels wide, four times the body's 136.8 points, so that it stays
# sharp on a display of two pixels per point. The three expressions share one
# outline, so that the overlay's cross-fade between them moves no edge, and
# the shadow and the distance field, made from the smiling one, fit them all:
# rendered alike, here, they stay so.
#
# The shared body, assets/icons/cyrano-mascot-shared-548.png, is opaque only
# where all three are: its holes are every expression's mouth, brow and eye.
# The overlay paints it under a cross-fade, so that only the features fade,
# and ImageMagick (`magick`) takes it as the smallest of the three in each
# channel, without the time chunks that would change it at each run.
set -euo pipefail
cd "$(dirname "$0")/.."

for expression in "" -neutral -worried; do
    rsvg-convert --width 548 "assets/cyrano-mascot$expression.svg" -o "assets/icons/cyrano-mascot$expression-548.png"
done
magick assets/icons/cyrano-mascot-548.png assets/icons/cyrano-mascot-neutral-548.png \
    assets/icons/cyrano-mascot-worried-548.png -evaluate-sequence min \
    -define png:exclude-chunks=date,time assets/icons/cyrano-mascot-shared-548.png
