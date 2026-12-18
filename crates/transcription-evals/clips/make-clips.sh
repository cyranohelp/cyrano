#!/usr/bin/env bash
# Makes the transcription evals' clips, all or those named, from the texts of
# clips.json: Gemini's text-to-speech reads each text with the voice of its
# language into a file, 16 kHz mono 16-bit FLAC, without the WAV file's other
# chunks, such as Gemini's signed content credentials. Not macOS's voices: their
# licence forbids publishing what they say. It needs `curl`, `jq` and `ffmpeg`,
# and the key in GEMINI_API_KEY, which costs money.
# Usage: make-clips.sh [<clip name>...]
set -euo pipefail
cd "$(dirname "$0")"

# The model of the site's demo voices (packages/site/scripts/demoVoices/).
SPEECH_MODEL="gemini-3.8-flash-tts"

if [[ -z "${GEMINI_API_KEY:-}" ]]; then
    echo "make-clips: set GEMINI_API_KEY" >&2
    exit 1
fi

# The language's name in English, which the style tag gives, and the voice
# that reads it: Gemini's voices speak every language.
language_name() {
    case "$1" in
        italian) echo "Italian" ;;
        english) echo "English" ;;
        lithuanian) echo "Lithuanian" ;;
        spanish) echo "Spanish" ;;
        french) echo "French" ;;
        german) echo "German" ;;
        portuguese) echo "European Portuguese" ;;
        polish) echo "Polish" ;;
        *)
            echo "make-clips: no language name for $1" >&2
            exit 1
            ;;
    esac
}

voice() {
    case "$1" in
        italian) echo "Kore" ;;
        english) echo "Aoede" ;;
        lithuanian) echo "Leda" ;;
        spanish) echo "Callirrhoe" ;;
        french) echo "Charon" ;;
        german) echo "Despina" ;;
        portuguese) echo "Erinome" ;;
        polish) echo "Laomedeia" ;;
        *)
            echo "make-clips: no voice for $1" >&2
            exit 1
            ;;
    esac
}

work_directory=$(mktemp -d)
trap 'rm -rf "$work_directory"' EXIT

made=0
while IFS=$'\t' read -r name language text; do
    if [[ $# -gt 0 ]] && ! printf '%s\n' "$@" | grep -qxF "$name"; then
        continue
    fi
    # A tag before the text sets the style: written out as a sentence, the
    # model reads it aloud.
    style="Plain, clear voice speaking $(language_name "$language"), at a natural conversational pace"
    jq -n --arg text "[$style] $text" --arg voice "$(voice "$language")" '{
        contents: [{parts: [{text: $text}]}],
        generationConfig: {
            responseModalities: ["AUDIO"],
            speechConfig: {voiceConfig: {prebuiltVoiceConfig: {voiceName: $voice}}}
        }
    }' >"$work_directory/request.json"
    curl --fail-with-body --silent --show-error \
        --header "x-goog-api-key: $GEMINI_API_KEY" \
        --header "Content-Type: application/json" \
        --data "@$work_directory/request.json" \
        "https://generativelanguage.googleapis.com/v1beta/models/$SPEECH_MODEL:generateContent" \
        >"$work_directory/answer.json"
    # The parts are pieces of one WAV file.
    : >"$work_directory/speech.wav"
    while read -r part; do
        printf '%s' "$part" | base64 --decode >>"$work_directory/speech.wav"
    done < <(jq -r '.candidates[0].content.parts[] | .inlineData.data // empty' "$work_directory/answer.json")
    ffmpeg -loglevel error -y -i "$work_directory/speech.wav" -map_metadata -1 \
        -ac 1 -ar 16000 -sample_fmt s16 "$name.flac"
    echo "make-clips: $name.flac"
    made=$((made + 1))
done < <(jq -r '.[] | [.name, .language, .text] | @tsv' clips.json)

if [[ "$made" -eq 0 ]]; then
    echo "make-clips: no clip matches" >&2
    exit 1
fi
