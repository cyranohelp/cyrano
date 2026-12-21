#!/usr/bin/env bash
# The architecture rules that tools do not check:
# - a source file has at most 250 lines before its #[cfg(test)] module;
# - a folder has at most 20 source files;
# - a source file holds one public item and is named after it;
# - lib.rs and mod.rs only declare modules and re-export, lib.rs only the
#   crate's public items;
# - the dependency rules of docs/ARCHITECTURE.md.
set -euo pipefail
cd "$(dirname "$0")/.."

MAXIMUM_LINES=250
MAXIMUM_FILES_PER_FOLDER=20
failures=0
fail() {
    echo "architecture: $1" >&2
    failures=$((failures + 1))
}

source_files=$(find crates -name '*.rs' -not -path '*/target/*' | sort)

# The rules that read the source files, in one pass of awk over them all: a
# process or more per file took a minute on CI's macOS runner. It prints a line
# per problem.
source_file_problems=$(awk -v maximum_lines="$MAXIMUM_LINES" -v maximum_files_per_folder="$MAXIMUM_FILES_PER_FOLDER" '
    # Names compare without underscores, so that `AppKitHost` lives in
    # `appkit_host.rs`.
    function squashed(name) {
        gsub(/_/, "", name)
        return tolower(name)
    }

    # What the file just read says only once it is read whole.
    function finish_file() {
        if (file == "") return
        # Lines before the test module. Integration tests under tests/ are all
        # test code and are not counted.
        if (!is_integration_test && line_count > maximum_lines)
            print file " has " line_count " lines outside its tests (at most " maximum_lines ")"
        # A source file holds one public item and is named after it: at most
        # one `pub` item besides constants, and the file named after it. A file
        # with no `pub` item but one `pub(crate)` item is named after that one.
        # Constants, the `pub(crate)` helpers, and files of several
        # `pub(crate)` items or of `impl` blocks only, have no name to match.
        if (public_count > 1)
            print file " holds several public items:" public_names
        else if (public_count == 1 && squashed(public_names) != " " squashed(stem))
            print file " is not named after its public item" public_names
        else if (public_count == 0 && crate_count == 1 && squashed(crate_names) != " " squashed(stem))
            print file " is not named after its item" crate_names
        if (offending != "")
            print file " does more than declare modules and re-export:" offending
    }

    FNR == 1 {
        finish_file()
        file = FILENAME
        stem = file
        sub(/^.*\//, "", stem)
        folder = substr(file, 1, length(file) - length(stem) - 1)
        files_in_folder[folder]++
        sub(/\.rs$/, "", stem)
        is_integration_test = file ~ /\/tests\//
        declares_modules = (stem == "lib" || stem == "mod") && !is_integration_test
        holds_items = file ~ /\/src\// && stem != "lib" && stem != "mod" && stem != "main"
        # A lib.rs re-exports only the public items of its crate; a mod.rs may
        # re-export items private to the crate too.
        re_export = stem == "lib" ? "^pub use " : "^pub([(]crate[)])? use "
        in_test_module = in_use = line_count = public_count = crate_count = 0
        public_names = crate_names = offending = ""
        split("", seen)
    }

    /^#\[cfg\(test\)\]/ { in_test_module = 1 }
    !in_test_module { line_count++ }

    # Each top-level item before the test module.
    holds_items && !in_test_module && /^pub(\(crate\))? +(async +|unsafe +|const +)*(fn|struct|enum|trait|type|union) +[A-Za-z_]/ {
        visibility = /^pub\(crate\)/ ? "crate" : "public"
        name = $0
        sub(/^pub(\(crate\))? +(async +|unsafe +|const +)*(fn|struct|enum|trait|type|union) +/, "", name)
        match(name, /^[A-Za-z_][A-Za-z0-9_]*/)
        name = substr(name, RSTART, RLENGTH)
        if (!((visibility, name) in seen)) {
            seen[visibility, name] = 1
            if (visibility == "public") {
                public_count++
                public_names = public_names " " name
            } else {
                crate_count++
                crate_names = crate_names " " name
            }
        }
    }

    # lib.rs and mod.rs: comments, attributes, module declarations, re-exports.
    declares_modules {
        if (in_use) {
            if ($0 ~ /;[[:space:]]*$/) in_use = 0
        } else if ($0 ~ re_export) {
            if ($0 !~ /;[[:space:]]*$/) in_use = 1
        } else if ($0 !~ /^[[:space:]]*$/ && $0 !~ /^\/\// && $0 !~ /^#!?\[/ &&
            $0 !~ /^(pub(\(crate\))? )?mod [a-z0-9_]+;$/) {
            offending = offending " line " FNR ": " $0
        }
    }

    END {
        finish_file()
        for (folder in files_in_folder)
            if (files_in_folder[folder] > maximum_files_per_folder)
                print folder " has " files_in_folder[folder] " source files (at most " maximum_files_per_folder ")"
    }
' $source_files)
if [ -n "$source_file_problems" ]; then
    while IFS= read -r problem; do
        fail "$problem"
    done <<< "$source_file_problems"
fi

# The workspace crates that a manifest's [dependencies] name.
workspace_dependencies() {
    awk '
        /^\[/ { in_dependencies = ($0 ~ /^\[(target\..*\.)?dependencies\]$/) ; next }
        in_dependencies && /^cyrano-/ { split($0, parts, /[ .=]/); print parts[1] }
    ' "$1"
}

ai_support_session_dependencies=$(awk '/^\[/ { in_dependencies = ($0 == "[dependencies]"); next } in_dependencies && NF { print }' crates/ai-support-session/Cargo.toml)
if [ -n "$ai_support_session_dependencies" ]; then
    fail "cyrano-ai-support-session must depend on no crate, but depends on: $ai_support_session_dependencies"
fi

for dependency in $(workspace_dependencies crates/theme/Cargo.toml); do
    fail "cyrano-theme must depend on no workspace crate, but depends on $dependency"
done

for dependency in $(workspace_dependencies crates/ui/Cargo.toml); do
    case "$dependency" in
        cyrano-ai-support-session | cyrano-theme) ;;
        *) fail "cyrano-ui must not depend on $dependency" ;;
    esac
done

# The desktop app's app ID, which the entrypoint and the tests against GNOME
# Shell register alike.
for dependency in $(workspace_dependencies crates/desktop-portal/Cargo.toml); do
    fail "cyrano-desktop-portal must depend on no workspace crate, but depends on $dependency"
done

for dependency in $(workspace_dependencies crates/screen-cast/Cargo.toml); do
    fail "cyrano-screen-cast must depend on no workspace crate, but depends on $dependency"
done

for dependency in $(workspace_dependencies crates/configuration/Cargo.toml); do
    fail "cyrano-configuration must depend on no workspace crate, but depends on $dependency"
done

for dependency in $(workspace_dependencies crates/settings/Cargo.toml); do
    case "$dependency" in
        cyrano-configuration | cyrano-memory | cyrano-theme) ;;
        *) fail "cyrano-settings must not depend on $dependency" ;;
    esac
done

for manifest in crates/requirement-implementations/*/Cargo.toml; do
    for dependency in $(workspace_dependencies "$manifest"); do
        case "$dependency" in
            cyrano-ai-support-session) ;;
            cyrano-cloud-client)
                # The OpenAI implementations reach OpenAI through Cyrano's
                # server when Cyrano is the AI provider.
                case "$manifest" in
                    */openai-*/Cargo.toml) ;;
                    *) fail "$manifest: only an OpenAI implementation may depend on $dependency" ;;
                esac
                ;;
            cyrano-websocket)
                case "$manifest" in
                    */openai-speech-*/Cargo.toml | */gemini-speech-*/Cargo.toml) ;;
                    *) fail "$manifest: only a speech implementation of an AI provider may depend on $dependency" ;;
                esac
                ;;
            cyrano-transcription-stream)
                case "$manifest" in
                    */openai-speech-recognizer/Cargo.toml | */gemini-speech-recognizer/Cargo.toml) ;;
                    *) fail "$manifest: only a speech recognizer of an AI provider may depend on $dependency" ;;
                esac
                ;;
            cyrano-speech-stream)
                case "$manifest" in
                    */openai-speech-synthesizer/Cargo.toml | */gemini-speech-synthesizer/Cargo.toml) ;;
                    *) fail "$manifest: only a speech synthesizer of an AI provider may depend on $dependency" ;;
                esac
                ;;
            cyrano-relay-client | cyrano-support-protocol)
                # The helper call receiver signals in the room of
                # the helper's support key, through the relay server.
                case "$manifest" in
                    */libwebrtc-helper-call-receiver/Cargo.toml) ;;
                    *) fail "$manifest: only the helper call receiver may depend on $dependency" ;;
                esac
                ;;
            cyrano-screen-cast)
                # The screen capturer and the helper call receiver
                # share the screen cast under Wayland, and the user's choice.
                case "$manifest" in
                    */screen-cast-portal-screen-capturer/Cargo.toml | */libwebrtc-helper-call-receiver/Cargo.toml) ;;
                    *) fail "$manifest: only the screen capturer of the screen cast portal and the helper call receiver may depend on $dependency" ;;
                esac
                ;;
            cyrano-guidance-prompt | cyrano-memory)
                case "$manifest" in
                    */openai-guidance-model/Cargo.toml | */gemini-guidance-model/Cargo.toml) ;;
                    *) fail "$manifest: only a guidance model of an AI provider may depend on $dependency" ;;
                esac
                ;;
            *) fail "$manifest: a requirement implementation must not depend on $dependency" ;;
        esac
    done
done

for dependency in $(workspace_dependencies crates/cloud-protocol/Cargo.toml); do
    fail "cyrano-cloud-protocol must depend on no workspace crate, but depends on $dependency"
done

for dependency in $(workspace_dependencies crates/support-protocol/Cargo.toml); do
    fail "cyrano-support-protocol must depend on no workspace crate, but depends on $dependency"
done

for dependency in $(workspace_dependencies crates/support-wasm/Cargo.toml); do
    if [ "$dependency" != "cyrano-support-protocol" ]; then
        fail "cyrano-support-wasm must not depend on $dependency"
    fi
done

# The relay server and the desktop app's client of it share the support
# protocol's wire types, and nothing else of each other.
for dependency in $(workspace_dependencies crates/relay-server/Cargo.toml); do
    if [ "$dependency" != "cyrano-support-protocol" ]; then
        fail "cyrano-relay-server must not depend on $dependency"
    fi
done

for dependency in $(workspace_dependencies crates/lambda-relay-server/Cargo.toml); do
    case "$dependency" in
        cyrano-relay-server | cyrano-support-protocol) ;;
        *) fail "cyrano-lambda-relay-server must not depend on $dependency" ;;
    esac
done

# The relay client opens its WebSocket as the speech implementations open
# theirs.
for dependency in $(workspace_dependencies crates/relay-client/Cargo.toml); do
    case "$dependency" in
        cyrano-support-protocol | cyrano-websocket) ;;
        *) fail "cyrano-relay-client must not depend on $dependency" ;;
    esac
done

for dependency in $(workspace_dependencies crates/websocket/Cargo.toml); do
    fail "cyrano-websocket must depend on no workspace crate, but depends on $dependency"
done

# The libraries that the implementations of several AI providers share know
# the requirements' types, and nothing else of the desktop app; the guidance
# prompt knows the memory too, which it reads and writes.
for library in speech-stream transcription-stream; do
    for dependency in $(workspace_dependencies "crates/$library/Cargo.toml"); do
        if [ "$dependency" != "cyrano-ai-support-session" ]; then
            fail "cyrano-$library must not depend on $dependency"
        fi
    done
done

for dependency in $(workspace_dependencies crates/guidance-prompt/Cargo.toml); do
    case "$dependency" in
        cyrano-ai-support-session | cyrano-memory) ;;
        *) fail "cyrano-guidance-prompt must not depend on $dependency" ;;
    esac
done

# The memory is shared by the guidance models, which write it, and the
# settings window, which shows it and forgets it.
for dependency in $(workspace_dependencies crates/memory/Cargo.toml); do
    fail "cyrano-memory must depend on no workspace crate, but depends on $dependency"
done

for dependency in $(workspace_dependencies crates/cloud-client/Cargo.toml); do
    if [ "$dependency" != "cyrano-cloud-protocol" ]; then
        fail "cyrano-cloud-client must not depend on $dependency"
    fi
done

for dependency in $(workspace_dependencies crates/fake-server/Cargo.toml); do
    if [ "$dependency" != "cyrano-cloud-protocol" ]; then
        fail "cyrano-fake-server must not depend on $dependency"
    fi
done

for dependency in $(workspace_dependencies crates/guidance-evals/Cargo.toml); do
    case "$dependency" in
        cyrano-ai-support-session | cyrano-configuration | cyrano-cloud-client | cyrano-openai-guidance-model) ;;
        cyrano-gemini-guidance-model | cyrano-guidance-prompt | cyrano-memory) ;;
        # The desktop app's own painting, for the images of what it shows
        # for each answer, which the site's benchmarks page lays over the
        # screenshots.
        cyrano-ui) ;;
        *) fail "cyrano-guidance-evals must not depend on $dependency" ;;
    esac
done

for dependency in $(workspace_dependencies crates/transcription-evals/Cargo.toml); do
    case "$dependency" in
        cyrano-ai-support-session | cyrano-configuration) ;;
        cyrano-openai-speech-recognizer | cyrano-gemini-speech-recognizer) ;;
        *) fail "cyrano-transcription-evals must not depend on $dependency" ;;
    esac
done

# What the tests against a real GNOME Shell share: no workspace crate, and
# only tests depend on it, as a dev-dependency.
for dependency in $(workspace_dependencies crates/gnome-shell-testing/Cargo.toml); do
    fail "cyrano-gnome-shell-testing must depend on no workspace crate, but depends on $dependency"
done
for manifest in $(find crates -name Cargo.toml -not -path '*/target/*' | sort); do
    if workspace_dependencies "$manifest" | grep -qx cyrano-gnome-shell-testing; then
        fail "$manifest: only tests may depend on cyrano-gnome-shell-testing, as a dev-dependency"
    fi
done

if [ "$failures" -gt 0 ]; then
    echo "architecture: $failures problem(s)" >&2
    exit 1
fi
echo "architecture: ok"
