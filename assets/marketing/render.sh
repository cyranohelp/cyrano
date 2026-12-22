#!/usr/bin/env bash
# Renders the marketing images from the logo and the icon, with ImageMagick
# (`magick`) and librsvg (`rsvg-convert`):
# - org-avatar.png, the GitHub organization's avatar;
# - social-preview.png, the repository's social preview on GitHub;
# - readme-hero.png / readme-hero-light.png, the README's hero banner (2x 838px);
# - setup-wizard.png / setup-wizard-light.png, the 3-step setup wizard (2x 838px);
# - og-<language>.png, the site's Open Graph images, also copied to
#   packages/site/public/assets/og/.
set -euo pipefail
cd "$(dirname "$0")/../.."

INK="#14161A"
SURFACE="#1E2126"
LIGHT_SURFACE="#F6F8FA"
LIGHT_FIELD="#FFFFFF"
LIGHT_BORDER="#D0D7DE"
LIGHT_SECONDARY="#57606A"
YELLOW="#FFD60A"
SUCCESS="#2AA53B"
WHITE="#FFFFFF"
SECONDARY_TEXT="#C8CCD2"
OUTLINE="#9AA0A8"
BORDER="#3A3F47"
BOLD_FONT="assets/fonts/AtkinsonHyperlegible-Bold.ttf"
REGULAR_FONT="assets/fonts/AtkinsonHyperlegible-Regular.ttf"
OUTPUT="assets/marketing"

work_directory=$(mktemp -d)
trap 'rm -rf "$work_directory"' EXIT

# The icon fills the avatar: GitHub rounds an organization's avatar itself.
rsvg-convert -w 500 -h 500 -b "$INK" assets/cyrano-icon-small.svg -o "$OUTPUT/org-avatar.png"

# The lead, in grey, with the runs between asterisks in white and bold, as the
# site's hero shows them, wrapped word by word at the given width, since
# ImageMagick's caption takes one font only. A word's runs stand side by side,
# so that punctuation after a run keeps the lead's font.
# Arguments: lead, type size, width, output, [regular_fill], [bold_fill].
render_lead() {
    local lead=$1 size=$2 width=$3 output=$4
    local regular_fill=${5:-$SECONDARY_TEXT}
    local bold_fill=${6:-$WHITE}
    local space_width
    space_width=$(($(magick -font "$REGULAR_FONT" -pointsize "$size" label:"x x" -format "%w" info:) - \
        $(magick -font "$REGULAR_FONT" -pointsize "$size" label:"xx" -format "%w" info:)))
    local line_height
    line_height=$(magick -font "$REGULAR_FONT" -pointsize "$size" label:"x" -format "%h" info:)
    local line_pitch=$((line_height + size / 4))

    local highlighted=0 x=0 line=0 run_index=0
    local -a composites=()
    # The words, split without expanding the asterisks as file names.
    local -a words=()
    read -r -a words <<<"$lead"
    local word
    for word in "${words[@]}"; do
        # The word's runs, split at the asterisks, each starting or ending
        # a highlight.
        local -a runs=()
        IFS='*' read -r -a runs <<<"$word"
        local -a run_images=() run_xs=()
        local word_width=0 run_number=0 run
        for run in "${runs[@]}"; do
            if ((run_number > 0)); then highlighted=$((1 - highlighted)); fi
            run_number=$((run_number + 1))
            [[ -n $run ]] || continue
            local font=$REGULAR_FONT fill=$regular_fill
            if ((highlighted)); then font=$BOLD_FONT fill=$bold_fill; fi
            local run_image="$work_directory/run-$run_index.png"
            run_index=$((run_index + 1))
            magick -background none -fill "$fill" -font "$font" -pointsize "$size" label:"$run" "$run_image"
            run_images+=("$run_image")
            run_xs+=("$word_width")
            word_width=$((word_width + $(magick identify -format "%w" "$run_image")))
        done
        # A word ending in an asterisk ends its highlight after it.
        if [[ $word == *\* ]]; then highlighted=$((1 - highlighted)); fi
        if ((x > 0 && x + word_width > width)); then
            line=$((line + 1))
            x=0
        fi
        local index
        for index in "${!run_images[@]}"; do
            composites+=("${run_images[$index]}" -geometry "+$((x + run_xs[index]))+$((line * line_pitch))" -composite)
        done
        x=$((x + word_width + space_width))
    done
    magick -size "${width}x$((line * line_pitch + line_height))" xc:none "${composites[@]}" "$output"
}

# A banner, as the site's hero: on the left the mascot, with the name under
# him in smaller type; on the right the headline on two white lines, with the
# yellow brush stroke behind the bottom of the line that has it, and under it
# the lead, smaller, grey with its highlights white and bold. The headline's type is as large as lets its
# longer line fit.
# Arguments: output, width, height, the line with the brush stroke (1 or 2),
# first line, second line, lead.
render_banner() {
    local output=$1 width=$2 height=$3 brush_stroke_line=$4 first_line=$5 second_line=$6 lead=$7
    local bg=$INK primary=$WHITE secondary=$SECONDARY_TEXT accent=$YELLOW
    local logo_height=$((height * 36 / 100))
    local logo_width=$((logo_height * 5159 / 3732))
    local margin=$((width * 7 / 100))
    local text_left=$((margin + logo_width + width * 5 / 100))
    local text_width=$((width - text_left - margin))
    local name_size=$((height * 8 / 100))
    local lead_size=$((height * 55 / 1000))

    sed "s/#FFD60A/$accent/g" assets/cyrano-logo.svg >"$work_directory/logo.svg"
    rsvg-convert -h "$logo_height" "$work_directory/logo.svg" -o "$work_directory/logo.png"
    magick -background none -fill "$primary" -font "$BOLD_FONT" -pointsize "$name_size" \
        label:"Cyrano" "$work_directory/name.png"
    # The mascot over his name, centred under him.
    magick -background none "$work_directory/logo.png" \
        \( -size 1x$((name_size / 3)) xc:none \) "$work_directory/name.png" \
        -gravity center -append "$work_directory/brand.png"

    # The headline's size: the hero's largest, or less where the longer line,
    # with the brush stroke's overhang, would not fit.
    local heading_size=$((height * 13 / 100))
    local longer_line_width
    longer_line_width=$(for line in "$first_line" "$second_line"; do
        magick -font "$BOLD_FONT" -pointsize 100 label:"$line" -format "%w\n" info:
    done | sort -n | tail -1)
    local fitting_size=$((text_width * 100 * 100 / (longer_line_width * 106)))
    if ((fitting_size < heading_size)); then heading_size=$fitting_size; fi

    # Each line, the brush stroke behind the bottom of the one that has it:
    # as on the site, 6% wider than the line, from 2% before it, 0.24 of the
    # type's size high and reaching 0.06 of it under the line's box.
    local line_number=0
    for line in "$first_line" "$second_line"; do
        line_number=$((line_number + 1))
        magick -background none -fill "$primary" -font "$BOLD_FONT" -pointsize "$heading_size" \
            -kerning "-$((heading_size / 100))" label:"$line" "$work_directory/line.png"
        if ((line_number == brush_stroke_line)); then
            local line_width line_height
            line_width=$(magick identify -format "%w" "$work_directory/line.png")
            line_height=$(magick identify -format "%h" "$work_directory/line.png")
            local stroke_width=$((line_width * 106 / 100))
            local stroke_height=$((heading_size * 24 / 100))
            printf '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 300 18" preserveAspectRatio="none" width="%s" height="%s"><path fill="%s" d="M3 11 C40 4 150 1 297 5 C299 5 299 8 296 8 C190 8 90 11 6 17 C1 17 0 12 3 11 Z"/></svg>' \
                "$stroke_width" "$stroke_height" "$accent" >"$work_directory/stroke.svg"
            rsvg-convert "$work_directory/stroke.svg" -o "$work_directory/stroke.png"
            magick -size "${stroke_width}x$((line_height + heading_size * 6 / 100))" xc:none \
                "$work_directory/stroke.png" -geometry "+0+$((line_height + heading_size * 6 / 100 - stroke_height - heading_size * 14 / 100))" -composite \
                "$work_directory/line.png" -geometry "+$((line_width * 2 / 100))+0" -composite \
                "$work_directory/line.png"
        fi
        cp "$work_directory/line.png" "$work_directory/line-$line_number.png"
    done
    render_lead "$lead" "$lead_size" "$text_width" "$work_directory/lead.png" "$secondary" "$primary"

    # The text block, stacked with gaps, then centred vertically; the brand
    # too.
    magick -background none "$work_directory/line-1.png" "$work_directory/line-2.png" \
        \( -size 1x$((lead_size * 3 / 4)) xc:none \) "$work_directory/lead.png" \
        -gravity west -append "$work_directory/text.png"
    local text_height brand_height brand_width
    text_height=$(magick identify -format "%h" "$work_directory/text.png")
    brand_height=$(magick identify -format "%h" "$work_directory/brand.png")
    brand_width=$(magick identify -format "%w" "$work_directory/brand.png")
    magick -size "${width}x${height}" "xc:$bg" \
        "$work_directory/brand.png" -geometry "+$((margin + (logo_width - brand_width) / 2))+$(((height - brand_height) / 2))" -composite \
        "$work_directory/text.png" -geometry "+${text_left}+$(((height - text_height) / 2))" -composite \
        -depth 8 "$output"
}

# Clip an image to rounded corners on a transparent background, in place.
# Arguments: file, radius.
round_corners() {
    local file=$1 radius=$2
    magick "$file" -alpha set \
        \( +clone -alpha extract \
           -draw "fill black polygon 0,0 0,${radius} ${radius},0 fill white circle ${radius},${radius} ${radius},0" \
           \( +clone -flip \) -compose Multiply -composite \
           \( +clone -flop \) -compose Multiply -composite \
        \) -alpha off -compose CopyOpacity -composite \
        -depth 8 "$file"
}

# Write a copy of assets/cyrano-logo.svg; for light mode, add an ink outline so
# that #FFD60A stays crisp on white. The ink also fills the gaps between the
# logo's shapes, 14 wide: the yellow grows by 3.5 on each side, which leaves
# them 7, about as wide as the 6.5 of the outline around it. The eye is a dot of
# its own, since the outline would leave a hole in its middle.
prepare_logo_svg() {
    local theme=$1 output=$2
    if [[ $theme == light* ]]; then
        local path_d
        path_d=$(sed -n 's/.*d="\([^"]*\)".*/\1/p' assets/cyrano-logo.svg)
        cat >"$output" <<EOF
<svg xmlns="http://www.w3.org/2000/svg" viewBox="-12 -12 540 398">
  <path fill="$INK" stroke="$INK" stroke-width="20" stroke-linejoin="round" fill-rule="evenodd" d="$path_d"/>
  <path fill="$YELLOW" stroke="$YELLOW" stroke-width="7" stroke-linejoin="round" fill-rule="evenodd" d="$path_d"/>
  <circle cx="321.63" cy="194.97" r="10" fill="$INK"/>
</svg>
EOF
    else
        cp assets/cyrano-logo.svg "$output"
    fi
}

# The README's hero banner (2x retina for GitHub's 838px content width = 1676px),
# full-width with no outer padding and a transparent background.
# Arguments: output, [theme: dark|light].
render_readme_hero() {
    local output=$1 theme=${2:-dark}
    local width=1676
    local primary=$WHITE secondary=$SECONDARY_TEXT
    if [[ $theme == light ]]; then
        primary=$INK
        secondary=$LIGHT_SECONDARY
    fi

    local logo_height=250
    local name_size=56
    local heading_size=108
    local lead_size=46
    local gap=76
    local v_pad=44

    prepare_logo_svg "$theme" "$work_directory/rh-logo.svg"
    rsvg-convert -h "$logo_height" "$work_directory/rh-logo.svg" -o "$work_directory/rh-logo.png"
    magick -background none -fill "$primary" -font "$BOLD_FONT" -pointsize "$name_size" \
        label:"Cyrano" "$work_directory/rh-name.png"
    magick -background none "$work_directory/rh-logo.png" \
        \( -size 1x16 xc:none \) "$work_directory/rh-name.png" \
        -gravity center -append "$work_directory/rh-brand.png"

    local brand_width brand_height
    brand_width=$(magick identify -format "%w" "$work_directory/rh-brand.png")
    brand_height=$(magick identify -format "%h" "$work_directory/rh-brand.png")
    local text_left=$((brand_width + gap))
    local text_width=$((width - text_left))

    # Headline line 1 ("Dead-simple") with yellow brush stroke behind bottom.
    magick -background none -fill "$primary" -font "$BOLD_FONT" -pointsize "$heading_size" \
        -kerning -1 label:"Dead-simple" "$work_directory/rh-l1.png"
    local l1_w l1_h stroke_w stroke_h
    l1_w=$(magick identify -format "%w" "$work_directory/rh-l1.png")
    l1_h=$(magick identify -format "%h" "$work_directory/rh-l1.png")
    stroke_w=$((l1_w * 106 / 100))
    stroke_h=$((heading_size * 24 / 100))
    printf '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 300 18" preserveAspectRatio="none" width="%s" height="%s"><path fill="%s" d="M3 11 C40 4 150 1 297 5 C299 5 299 8 296 8 C190 8 90 11 6 17 C1 17 0 12 3 11 Z"/></svg>' \
        "$stroke_w" "$stroke_h" "$YELLOW" >"$work_directory/rh-stroke.svg"
    rsvg-convert "$work_directory/rh-stroke.svg" -o "$work_directory/rh-stroke.png"
    magick -size "${stroke_w}x$((l1_h + heading_size * 6 / 100))" xc:none \
        "$work_directory/rh-stroke.png" -geometry "+0+$((l1_h + heading_size * 6 / 100 - stroke_h - heading_size * 14 / 100))" -composite \
        "$work_directory/rh-l1.png" -geometry "+$((l1_w * 2 / 100))+0" -composite \
        "$work_directory/rh-l1.png"

    magick -background none -fill "$primary" -font "$BOLD_FONT" -pointsize "$heading_size" \
        -kerning -1 label:"tech support" "$work_directory/rh-l2.png"

    render_lead "An AI-powered *on-screen guide* that helps your parents *solve computer problems on their own*." \
        "$lead_size" "$text_width" "$work_directory/rh-lead.png" "$secondary" "$primary"

    magick -background none "$work_directory/rh-l1.png" "$work_directory/rh-l2.png" \
        \( -size 1x28 xc:none \) "$work_directory/rh-lead.png" \
        -gravity west -append "$work_directory/rh-text.png"

    local text_height content_height height
    text_height=$(magick identify -format "%h" "$work_directory/rh-text.png")
    content_height=$brand_height
    if ((text_height > content_height)); then content_height=$text_height; fi
    height=$((content_height + 2 * v_pad))

    magick -size "${width}x${height}" xc:none \
        "$work_directory/rh-brand.png" -geometry "+0+$(((height - brand_height) / 2))" -composite \
        "$work_directory/rh-text.png" -geometry "+${text_left}+$(((height - text_height) / 2))" -composite \
        -depth 8 "$output"
}

# The README's picture of the three setup wizard steps (2x retina for 838px =
# 1676px), full-width with no outer padding and a transparent background.
# Arguments: output, [theme: dark|light].
render_setup_wizard() {
    local output=$1 theme=${2:-dark}
    local width=1676 height=344
    local card=$SURFACE field=$INK border=$BORDER primary=$WHITE secondary=$SECONDARY_TEXT arrow=$OUTLINE
    local badge_stroke="none" selected_border=$YELLOW f12_border=$YELLOW toggle_stroke="none"
    if [[ $theme == light ]]; then
        card=$LIGHT_SURFACE
        field=$LIGHT_FIELD
        border=$LIGHT_BORDER
        primary=$INK
        secondary=$LIGHT_SECONDARY
        arrow=$LIGHT_SECONDARY
        badge_stroke=$INK
        selected_border=$INK
        f12_border=$INK
        toggle_stroke=$INK
    fi

    # 3 step cards across full 1676px width:
    # card width = 524, gap = 52 (with arrow centred in gap) -> 524*3 + 52*2 = 1676.
    # Card x = 0, 576, 1152 (inset 2px for crisp stroke).
    cat >"$work_directory/setup-wizard-bg.svg" <<EOF
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 $width $height" width="$width" height="$height">
  <!-- 3 step cards -->
  <rect x="2" y="2" width="520" height="340" rx="10" fill="$card" stroke="$border" stroke-width="2.5"/>
  <rect x="578" y="2" width="520" height="340" rx="10" fill="$card" stroke="$border" stroke-width="2.5"/>
  <rect x="1154" y="2" width="520" height="340" rx="10" fill="$card" stroke="$border" stroke-width="2.5"/>

  <!-- Arrows between cards -->
  <path d="M536 172h26M553 163l9 9-9 9" fill="none" stroke="$arrow" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>
  <path d="M1112 172h26M1129 163l9 9-9 9" fill="none" stroke="$arrow" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"/>

  <!-- Step 1: AI provider -->
  <circle cx="56" cy="54" r="20" fill="$YELLOW" stroke="$badge_stroke" stroke-width="2.5"/>
  <rect x="36" y="148" width="218" height="68" rx="8" fill="$field" stroke="$selected_border" stroke-width="3"/>
  <circle cx="72" cy="182" r="12" fill="none" stroke="$selected_border" stroke-width="3"/>
  <circle cx="72" cy="182" r="6" fill="$selected_border"/>
  <rect x="270" y="148" width="218" height="68" rx="8" fill="$field" stroke="$border" stroke-width="2"/>
  <circle cx="306" cy="182" r="12" fill="none" stroke="$secondary" stroke-width="2.5"/>
  <rect x="36" y="236" width="452" height="66" rx="8" fill="$field" stroke="$border" stroke-width="2"/>
  <circle cx="454" cy="269" r="15" fill="$SUCCESS"/>
  <path d="M446 269l5.5 5.5L462 263" fill="none" stroke="$WHITE" stroke-width="3.2" stroke-linecap="round" stroke-linejoin="round"/>

  <!-- Step 2: Permissions -->
  <circle cx="632" cy="54" r="20" fill="$YELLOW" stroke="$badge_stroke" stroke-width="2.5"/>
  <rect x="612" y="148" width="452" height="68" rx="8" fill="$field" stroke="$border" stroke-width="2"/>
  <circle cx="1030" cy="182" r="15" fill="$SUCCESS"/>
  <path d="M1022 182l5.5 5.5L1038 176" fill="none" stroke="$WHITE" stroke-width="3.2" stroke-linecap="round" stroke-linejoin="round"/>
  <rect x="612" y="236" width="452" height="68" rx="8" fill="$field" stroke="$border" stroke-width="2"/>
  <circle cx="1030" cy="270" r="15" fill="$SUCCESS"/>
  <path d="M1022 270l5.5 5.5L1038 264" fill="none" stroke="$WHITE" stroke-width="3.2" stroke-linecap="round" stroke-linejoin="round"/>

  <!-- Step 3: Basic settings -->
  <circle cx="1208" cy="54" r="20" fill="$YELLOW" stroke="$badge_stroke" stroke-width="2.5"/>
  <rect x="1188" y="148" width="452" height="68" rx="8" fill="$field" stroke="$border" stroke-width="2"/>
  <rect x="1552" y="166" width="64" height="32" rx="16" fill="$YELLOW" stroke="$toggle_stroke" stroke-width="2"/>
  <circle cx="1600" cy="182" r="11" fill="$INK"/>
  <rect x="1188" y="236" width="452" height="68" rx="8" fill="$field" stroke="$border" stroke-width="2"/>
  <rect x="1544" y="250" width="72" height="40" rx="6" fill="$card" stroke="$f12_border" stroke-width="2.5"/>
</svg>
EOF
    rsvg-convert "$work_directory/setup-wizard-bg.svg" -o "$work_directory/setup-wizard-bg.png"

    render_label() {
        local font=$1 size=$2 fill=$3 text=$4 out=$5
        magick -background none -fill "$fill" -font "$font" -pointsize "$size" label:"$text" "$out"
    }

    render_label "$BOLD_FONT" 24 "$INK" "1" "$work_directory/sw-n1.png"
    render_label "$BOLD_FONT" 24 "$INK" "2" "$work_directory/sw-n2.png"
    render_label "$BOLD_FONT" 24 "$INK" "3" "$work_directory/sw-n3.png"

    render_label "$BOLD_FONT" 30 "$primary" "AI provider" "$work_directory/sw-t1.png"
    render_label "$BOLD_FONT" 30 "$primary" "Permissions" "$work_directory/sw-t2.png"
    render_label "$BOLD_FONT" 30 "$primary" "Basic settings" "$work_directory/sw-t3.png"

    render_label "$REGULAR_FONT" 23 "$secondary" "Choose OpenAI or Gemini" "$work_directory/sw-s1.png"
    render_label "$REGULAR_FONT" 23 "$secondary" "macOS & Wayland" "$work_directory/sw-s2.png"
    render_label "$REGULAR_FONT" 23 "$secondary" "Voice, language & shortcut" "$work_directory/sw-s3.png"

    render_label "$BOLD_FONT" 24 "$primary" "OpenAI" "$work_directory/sw-openai.png"
    render_label "$REGULAR_FONT" 24 "$secondary" "Gemini" "$work_directory/sw-gemini.png"
    render_label "$REGULAR_FONT" 24 "$secondary" "API key" "$work_directory/sw-key.png"

    render_label "$REGULAR_FONT" 24 "$primary" "Microphone" "$work_directory/sw-mic.png"
    render_label "$REGULAR_FONT" 24 "$primary" "Screen" "$work_directory/sw-scr.png"

    render_label "$REGULAR_FONT" 24 "$primary" "Read aloud" "$work_directory/sw-read.png"
    render_label "$REGULAR_FONT" 24 "$primary" "Shortcut" "$work_directory/sw-shortcut.png"
    render_label "$BOLD_FONT" 21 "$primary" "F12" "$work_directory/sw-f12.png"

    magick "$work_directory/setup-wizard-bg.png" \
        "$work_directory/sw-n1.png" -geometry "+50+39" -composite \
        "$work_directory/sw-n2.png" -geometry "+626+39" -composite \
        "$work_directory/sw-n3.png" -geometry "+1202+39" -composite \
        "$work_directory/sw-t1.png" -geometry "+92+36" -composite \
        "$work_directory/sw-t2.png" -geometry "+668+36" -composite \
        "$work_directory/sw-t3.png" -geometry "+1244+36" -composite \
        "$work_directory/sw-s1.png" -geometry "+36+94" -composite \
        "$work_directory/sw-s2.png" -geometry "+612+94" -composite \
        "$work_directory/sw-s3.png" -geometry "+1188+94" -composite \
        "$work_directory/sw-openai.png" -geometry "+102+167" -composite \
        "$work_directory/sw-gemini.png" -geometry "+336+167" -composite \
        "$work_directory/sw-key.png" -geometry "+60+255" -composite \
        "$work_directory/sw-mic.png" -geometry "+636+167" -composite \
        "$work_directory/sw-scr.png" -geometry "+636+255" -composite \
        "$work_directory/sw-read.png" -geometry "+1212+167" -composite \
        "$work_directory/sw-shortcut.png" -geometry "+1212+255" -composite \
        "$work_directory/sw-f12.png" -geometry "+1562+258" -composite \
        -bordercolor none -border 0x28 \
        -depth 8 "$output"
}

# The hero's headline, with its brush stroke on the same line, and its lead
# without Cyrano's name, which the brand beside it says, and its highlights
# between asterisks.
render_readme_hero "$OUTPUT/readme-hero.png" dark
render_readme_hero "$OUTPUT/readme-hero-light.png" light
render_setup_wizard "$OUTPUT/setup-wizard.png" dark
render_setup_wizard "$OUTPUT/setup-wizard-light.png" light
render_banner "$OUTPUT/social-preview.png" 1280 640 1 \
    "Dead-simple" "tech support" "An AI-powered *on-screen guide* that helps your parents *solve computer problems on their own*."
render_banner "$OUTPUT/og-en.png" 1200 630 1 \
    "Dead-simple" "tech support" "An AI-powered *on-screen guide* that helps your parents *solve computer problems on their own*."
render_banner "$OUTPUT/og-it.png" 1200 630 2 \
    "Assistenza tecnica" "semplicissima" "Una *guida sullo schermo* basata sull'IA che aiuta i tuoi genitori a *risolvere i problemi al computer da soli*."
render_banner "$OUTPUT/og-lt.png" 1200 630 1 \
    "Itin paprasta" "techninė pagalba" "DI paremtas *gidas ekrane*, padedantis jūsų tėvams *savarankiškai išspręsti kompiuterio problemas*."
render_banner "$OUTPUT/og-de.png" 1200 630 2 \
    "Computerhilfe" "ganz einfach" "Ein KI-gestützter *Wegweiser auf dem Bildschirm*, der deinen Eltern hilft, *Computerprobleme ganz allein zu lösen*."
render_banner "$OUTPUT/og-es.png" 1200 630 2 \
    "Soporte técnico" "sencillísimo" "Una *guía en pantalla* con IA que ayuda a tus padres a *resolver problemas del ordenador por su cuenta*."
render_banner "$OUTPUT/og-fr.png" 1200 630 2 \
    "Assistance technique" "simplissime" "Un *guide à l’écran* basé sur l’IA qui aide vos parents à *résoudre leurs problèmes d’ordinateur par eux-mêmes*."
render_banner "$OUTPUT/og-pl.png" 1200 630 1 \
    "Banalnie prosta" "pomoc techniczna" "Oparty na AI *przewodnik na ekranie*, który pomaga twoim rodzicom *samodzielnie rozwiązywać problemy z komputerem*."
render_banner "$OUTPUT/og-pt.png" 1200 630 2 \
    "Apoio técnico" "simplíssimo" "Um *guia no ecrã* com IA que ajuda os seus pais a *resolver problemas de computador sozinhos*."

mkdir -p packages/site/public/assets/og
cp "$OUTPUT"/og-*.png packages/site/public/assets/og/
