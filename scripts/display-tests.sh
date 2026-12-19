#!/usr/bin/env bash
# The tests that need a display, which `#[ignore]` marks: those of the
# requirement implementations that capture the screen and read the pointer,
# and on Windows those of the user interface's windows.
# They run one at a time, since they paint or cover the screen and move the
# pointer. scripts/qa/system-dependent-checks.sh runs them on Linux, and on
# macOS in CI; `mise run test:display` runs them alone. Those that need GNOME Shell on Wayland run in
# scripts/gnome-shell-tests.sh instead.
#
# - On Linux, under Xvfb, on a display of their own.
# - On macOS, on the display of the desktop session, whose pointer they move:
#   the process that runs them needs the permissions to record the screen and to
#   post events, which GitHub's macOS runners grant to their jobs. Elsewhere
#   macOS asks for them, for the terminal, at the first run.
# - On Windows, in Git Bash, on the display of the interactive session, whose
#   pointer they move, as GitHub's Windows runners have one.
set -euo pipefail
cd "$(dirname "$0")/.."

# The prebuilt libwebrtc of scripts/libwebrtc-pin.sh, verified.
LK_CUSTOM_WEBRTC=$(scripts/fetch-libwebrtc.sh)
export LK_CUSTOM_WEBRTC

case "$(uname -s)" in
    Linux)
        if ! command -v xvfb-run > /dev/null; then
            echo "display tests: xvfb-run is missing: install the package xvfb (sudo apt install xvfb)" >&2
            exit 1
        fi
        # The tests that need GNOME Shell run in scripts/gnome-shell-tests.sh.
        source scripts/gnome-shell-tests/packages.sh
        excluded_packages=()
        for package in "${gnome_shell_test_packages[@]}"; do
            excluded_packages+=(--exclude "$package")
        done
        # xcap captures through the Wayland portals when the desktop session
        # looks like Wayland's, as a developer's desktop may: the tests are of X11.
        # Without -noreset, Xvfb resets whenever its last client disconnects,
        # and refuses the next test's connection meanwhile.
        env -u WAYLAND_DISPLAY XDG_SESSION_TYPE=x11 \
            xvfb-run --auto-servernum --server-args="-screen 0 1280x800x24 -noreset" \
            cargo test --workspace "${excluded_packages[@]}" --tests -- --ignored --test-threads=1
        ;;
    Darwin)
        cargo test --workspace --tests -- --ignored --test-threads=1
        ;;
    MINGW* | MSYS*)
        cargo test --workspace --tests -- --ignored --test-threads=1
        ;;
    *)
        echo "display tests: no display tests for $(uname -s)" >&2
        exit 1
        ;;
esac
