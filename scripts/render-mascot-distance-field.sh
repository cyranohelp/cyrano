#!/usr/bin/env bash
# Renders assets/icons/cyrano-mascot-distance-field.png, the signed distance
# field of the mascot's body that the overlay's backdrop follows, from
# assets/cyrano-mascot.svg, with librsvg (`rsvg-convert`) and the cyrano-ui
# example `mascot_distance_field`.
#
# librsvg draws the body exactly as the overlay shows it, clipped to the SVG's
# viewBox, at 16 pixels per point, with the field's margin of 128 points around
# it and a pixel's centre on each of its samples, a point apart. The
# example fits an oval around the body's raster, and gives each sample's
# distance to it. The sizes here and the constants of the example and of the
# overlay's MascotDistanceField go together.
set -euo pipefail
cd "$(dirname "$0")/.."

# The body's drawing is 0.36 points per unit of the SVG, 136.8 by 126.72
# points. The field's 394 by 384 samples, from 128 points above and left of
# the body, cover it and its margin; the raster has 16 pixels per sample.
RASTER_WIDTH=6289
RASTER_HEIGHT=6129
PIXELS_PER_POINT=16
MARGIN=128

work_directory=$(mktemp -d)
trap 'rm -rf "$work_directory"' EXIT

# The body as a nested SVG, which clips it to its viewBox, in a frame whose
# units are points and whose first pixel's centre is the field's first sample.
frame_left=$(echo "scale=6; -$MARGIN - 0.5 / $PIXELS_PER_POINT" | bc)
frame_width=$(echo "scale=6; $RASTER_WIDTH / $PIXELS_PER_POINT" | bc)
frame_height=$(echo "scale=6; $RASTER_HEIGHT / $PIXELS_PER_POINT" | bc)
body=$(sed 's/width="380" height="352"/x="0" y="0" width="136.8" height="126.72"/' assets/cyrano-mascot.svg)
cat > "$work_directory/frame.svg" << EOF
<svg xmlns="http://www.w3.org/2000/svg" width="$RASTER_WIDTH" height="$RASTER_HEIGHT" viewBox="$frame_left $frame_left $frame_width $frame_height">$body</svg>
EOF
rsvg-convert "$work_directory/frame.svg" -o "$work_directory/raster.png"
cargo run --release --quiet --package cyrano-ui --example mascot_distance_field -- \
    "$work_directory/raster.png" assets/icons/cyrano-mascot-distance-field.png
