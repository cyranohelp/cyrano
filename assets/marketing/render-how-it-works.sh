#!/usr/bin/env bash
# Renders the README's picture of how Cyrano works, how-it-works.png and
# how-it-works-light.png (2x retina for GitHub's 838px content width = 1676px),
# full-width with a transparent background, with librsvg (`rsvg-convert`) and
# ImageMagick (`magick`).
#
# Everything is drawn here but the man, how-it-works-man.png: OpenAI's
# gpt-image-2.6-sunburst made him, on a transparent background.
set -euo pipefail
cd "$(dirname "$0")/../.."

INK="#14161A"
SURFACE="#1E2126"
LIGHT_SURFACE="#F6F8FA"
LIGHT_SECONDARY="#57606A"
YELLOW="#FFD60A"
WHITE="#FFFFFF"
OUTLINE="#9AA0A8"
BOLD_FONT="assets/fonts/AtkinsonHyperlegible-Bold.ttf"
OUTPUT="assets/marketing"

work_directory=$(mktemp -d)
trap 'rm -rf "$work_directory"' EXIT

# librsvg finds fonts by family only, so it gets a fontconfig that knows the
# repository's fonts and no others. On macOS, Pango uses fontconfig only when
# told to.
cat >"$work_directory/fonts.conf" <<EOF
<?xml version="1.0"?>
<!DOCTYPE fontconfig SYSTEM "fonts.dtd">
<fontconfig>
  <dir>$PWD/assets/fonts</dir>
  <cachedir>$work_directory/font-cache</cachedir>
</fontconfig>
EOF
export FONTCONFIG_FILE="$work_directory/fonts.conf" PANGOCAIRO_BACKEND=fc

MAN=$(base64 <"$OUTPUT/how-it-works-man.png" | tr -d '\n')
MASCOT_PATH=$(sed -n 's/.* d="\([^"]*\)".*/\1/p' assets/cyrano-mascot.svg)
NOSE_PATH="M380 205.6H488V176L558 220.8L488 265.6V236H380Z"

# Each step, its illustration and its caption, is drawn in a column of its own,
# 500 wide, with the illustration from 160 to 440 down. The picture shows the
# columns smaller, so that they stay under the hero above them in the README,
# and far apart, a little in from its edges and with the arrows in the middle of
# the gaps. The room above and below is part of the picture, since
# the README cannot set margins.
STEP_SCALE=0.77
STEP_TOP=61

CAPTION_SIZE=42
CAPTION_LINE_HEIGHT=50
CAPTION_MIDDLE=533
BADGE_RADIUS=32
BADGE_GAP=18

# A step's number and caption, centred together under its illustration, the
# number and the caption's lines all centred on the same height.
# Arguments: number, badge outline, text colour, lines.
caption() {
    local number=$1 badge_stroke=$2 fill=$3
    shift 3
    local line text_width=0 line_width
    for line in "$@"; do
        line_width=$(magick -font "$BOLD_FONT" -pointsize "$CAPTION_SIZE" label:"$line" -format "%w" info:)
        if ((line_width > text_width)); then text_width=$line_width; fi
    done
    local left=$((250 - (2 * BADGE_RADIUS + BADGE_GAP + text_width) / 2))
    local badge_x=$((left + BADGE_RADIUS)) text_x=$((left + 2 * BADGE_RADIUS + BADGE_GAP))
    echo "<circle cx='$badge_x' cy='$CAPTION_MIDDLE' r='$BADGE_RADIUS' fill='$YELLOW' stroke='$badge_stroke' stroke-width='3'/>"
    echo "<text x='$badge_x' y='$((CAPTION_MIDDLE + 13))' text-anchor='middle' font-size='38' fill='$INK'>$number</text>"
    # The lines reach from the first one's capitals, 0.67 of the type's size
    # high, to the last one's baseline.
    local baseline=$((CAPTION_MIDDLE + (CAPTION_SIZE * 67 / 100 - ($# - 1) * CAPTION_LINE_HEIGHT) / 2))
    for line in "$@"; do
        echo "<text x='$text_x' y='$baseline' font-size='$CAPTION_SIZE' fill='$fill'>$line</text>"
        baseline=$((baseline + CAPTION_LINE_HEIGHT))
    done
}

# Arguments: output, theme (dark|light).
render_how_it_works() {
    local output=$1 theme=$2
    local primary=$WHITE arrow=$OUTLINE
    # The outline that keeps yellow and white shapes crisp on a white page.
    local shape_stroke="none" window_stroke="none"
    # Without an outline, the waveform's bars need more body of their own.
    local bar_width=12
    local key_face_top=$WHITE key_face_bottom="#DDE2EA" key_body="#A3ADBD" key_label=$INK
    local side_key_face="#31363F" side_key_body=$SURFACE side_key_stroke="#505763" side_key_label=$OUTLINE
    if [[ $theme == light ]]; then
        primary=$INK
        arrow=$LIGHT_SECONDARY
        shape_stroke=$INK
        window_stroke=$INK
        bar_width=10
        key_face_top="#343A44" key_face_bottom="#22262D" key_body=$INK key_label=$WHITE
        side_key_face=$LIGHT_SURFACE side_key_body="#D3DAE2" side_key_stroke="#AEB7C2" side_key_label=$LIGHT_SECONDARY
    fi

    # The waveform's bars: x and half of the height.
    local bars="" bar
    for bar in 292,12 320,28 348,20 376,46 404,26 432,36 460,14; do
        bars+="M${bar%,*} $((365 - ${bar#*,}))V$((365 + ${bar#*,}))"
    done
    local rays="M250 164V204M191 178L207 212M309 178L293 212"

    # Shapes with round caps get their outline from a wider stroke behind them.
    local rays_outline="" bars_outline=""
    if [[ $theme == light ]]; then
        rays_outline="<path d='$rays' stroke='$INK' stroke-width='19'/>"
        bars_outline="<path d='$bars' stroke='$INK' stroke-width='15'/>"
    fi

    cat >"$work_directory/how-it-works.svg" <<EOF
<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 1676 576" width="1676" height="576" font-family="Atkinson Hyperlegible" font-weight="700">
  <defs>
    <linearGradient id="key-face" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="$key_face_top"/><stop offset="1" stop-color="$key_face_bottom"/>
    </linearGradient>
    <!-- Masks, not clip paths: librsvg clips each shape by itself, whose
         layered edges leave a pale fringe. -->
    <mask id="portrait" maskUnits="userSpaceOnUse" x="0" y="180" width="260" height="260">
      <circle cx="130" cy="310" r="130" fill="#FFFFFF"/>
    </mask>
    <mask id="window" maskUnits="userSpaceOnUse" x="0" y="160" width="500" height="280">
      <rect y="160" width="500" height="280" rx="21" fill="#FFFFFF"/>
    </mask>
    <filter id="shadow" x="-20%" y="-20%" width="140%" height="150%">
      <feDropShadow dx="0" dy="5" stdDeviation="7" flood-color="$INK" flood-opacity="0.45"/>
    </filter>
  </defs>

  <!-- The title, over the hero's brush stroke. -->
  <svg x="650.5" y="114" width="375" height="18" viewBox="0 0 300 18" preserveAspectRatio="none">
    <path fill="$YELLOW" d="M3 11 C40 4 150 1 297 5 C299 5 299 8 296 8 C190 8 90 11 6 17 C1 17 0 12 3 11 Z"/>
  </svg>
  <text x="838" y="111" text-anchor="middle" font-size="58" letter-spacing="-1" fill="$primary">How it works</text>

  <!-- The arrows between the steps. -->
  <g fill="none" stroke="$arrow" stroke-width="4" stroke-linecap="round" stroke-linejoin="round">
    <path d="M518 292h38M544 280l12 12-12 12"/>
    <path d="M1120 292h38M1146 280l12 12-12 12"/>
  </g>

  <!-- Step 1: F12 between its neighbours. -->
  <g transform="translate(44 $STEP_TOP) scale($STEP_SCALE)">
    <g stroke-linejoin="round">
      <g id="side-key">
        <path d="M27 282H105L112 422H20Z" fill="$side_key_stroke" stroke="$side_key_stroke" stroke-width="35"/>
        <path d="M27 282H105L112 422H20Z" fill="$side_key_body" stroke="$side_key_body" stroke-width="30"/>
        <path d="M31 282H101L105 390H27Z" fill="$side_key_face" stroke="$side_key_face" stroke-width="30"/>
      </g>
      <use xlink:href="#side-key" x="368"/>
      <path d="M166 250H334L342 418H158Z" fill="$key_body" stroke="$key_body" stroke-width="44"/>
      <path d="M170 250H330L335 378H165Z" fill="url(#key-face)" stroke="url(#key-face)" stroke-width="40"/>
    </g>
    <text x="66" y="348" text-anchor="middle" font-size="36" fill="$side_key_label">F11</text>
    <text x="250" y="338" text-anchor="middle" font-size="70" fill="$key_label">F12</text>
    <g fill="none" stroke-linecap="round">
      $rays_outline
      <path d="$rays" stroke="$YELLOW" stroke-width="13"/>
    </g>
    $(caption 1 "$shape_stroke" "$primary" "They hold F12.")
  </g>

  <!-- Step 2: the man, his question, and his voice. -->
  <g transform="translate(645.5 $STEP_TOP) scale($STEP_SCALE)">
    <g mask="url(#portrait)">
      <rect y="180" width="260" height="260" fill="$YELLOW"/>
      <image x="-12" y="192" width="250" height="250" xlink:href="data:image/png;base64,$MAN"/>
    </g>
    <circle cx="130" cy="310" r="128.5" fill="none" stroke="$shape_stroke" stroke-width="3"/>
    <path d="M216 161.5H472.5a26 26 0 0 1 26 26V256a26 26 0 0 1-26 26H272Q244 318 188 328Q222 308 228 282H216a26 26 0 0 1-26-26V187.5a26 26 0 0 1 26-26Z"
      fill="$WHITE" stroke="$INK" stroke-width="3" stroke-linejoin="round"/>
    <g font-size="26" fill="$INK" text-anchor="middle">
      <text x="344" y="213">“How do I attach a</text>
      <text x="344" y="247">photo to this email?”</text>
    </g>
    <g fill="none" stroke-linecap="round">
      $bars_outline
      <path d="$bars" stroke="$YELLOW" stroke-width="$bar_width"/>
    </g>
    $(caption 2 "$shape_stroke" "$primary" "They ask in their" "own words.")
  </g>

  <!-- Step 3: a window as Cyrano dims it, with the target left bright. -->
  <g transform="translate(1247 $STEP_TOP) scale($STEP_SCALE)">
    <g mask="url(#window)">
      <rect y="160" width="500" height="280" fill="$WHITE"/>
      <rect y="160" width="500" height="46" fill="#E6E9ED"/>
      <path d="M0 206H500M0 294H500" stroke="#C9CED6" stroke-width="2"/>
      <circle cx="28" cy="183" r="8" fill="#FF5F57"/>
      <circle cx="54" cy="183" r="8" fill="#FEBC2E"/>
      <circle cx="80" cy="183" r="8" fill="#28C840"/>
      <text x="250" y="191" text-anchor="middle" font-size="22" fill="$INK">New message</text>
      <rect x="18" y="225" width="120" height="50" rx="10" fill="#0A6CFF"/>
      <path d="M35 249l20-9-7 20-4-8zM44 252l11-12" fill="none" stroke="$WHITE" stroke-width="2.5" stroke-linejoin="round"/>
      <text x="65" y="258" font-size="23" fill="$WHITE">Send</text>
      <path d="M27 324H92M27 362H473M27 400H400" stroke="#C9CED6" stroke-width="14" stroke-linecap="round"/>
      <rect y="160" width="500" height="280" fill="$INK" fill-opacity="0.47"/>
    </g>
    <rect x="1.5" y="161.5" width="497" height="277" rx="20" fill="none" stroke="$window_stroke" stroke-width="3"/>
    <rect x="160" y="221" width="150" height="58" rx="13" fill="$WHITE" stroke="$YELLOW" stroke-width="6"/>
    <path transform="translate(182 236) scale(1.15)" d="M21 11l-9.2 9.2a6 6 0 0 1-8.5-8.5l9.2-9.2a4 4 0 0 1 5.7 5.7l-9.2 9.2a2 2 0 0 1-2.8-2.8l8.5-8.5" fill="none" stroke="$INK" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"/>
    <text x="216" y="258" font-size="24" fill="$INK">Attach</text>
    <!-- The mascot, mirrored, with his nose stretched to the target, and the
         ink outline that the light hero gives him, as render.sh explains. -->
    <g filter="url(#shadow)">
      <g transform="translate(488.5 184.9) scale(-0.295 0.295)" stroke-linejoin="round">
        <g fill="$INK" stroke="$INK" stroke-width="20">
          <path fill-rule="evenodd" d="$MASCOT_PATH"/>
          <path d="$NOSE_PATH"/>
        </g>
        <g fill="$YELLOW" stroke="$YELLOW" stroke-width="7">
          <path fill-rule="evenodd" d="$MASCOT_PATH"/>
          <path d="$NOSE_PATH"/>
        </g>
        <circle cx="321.63" cy="194.97" r="10" fill="$INK"/>
      </g>
    </g>
    <g filter="url(#shadow)">
      <path d="M133 312H217L235 290L253 312H337a20 20 0 0 1 20 20V376a20 20 0 0 1-20 20H133a20 20 0 0 1-20-20V332a20 20 0 0 1 20-20Z"
        fill="$INK" stroke="$YELLOW" stroke-width="4" stroke-linejoin="round"/>
      <text x="235" y="366" text-anchor="middle" font-size="34" fill="$WHITE">Click Attach</text>
    </g>
    $(caption 3 "$shape_stroke" "$primary" "Cyrano points at" "what to click next.")
  </g>
</svg>
EOF
    rsvg-convert "$work_directory/how-it-works.svg" -o "$work_directory/how-it-works.png"
    magick "$work_directory/how-it-works.png" -strip -depth 8 "$output"
}

render_how_it_works "$OUTPUT/how-it-works.png" dark
render_how_it_works "$OUTPUT/how-it-works-light.png" light
