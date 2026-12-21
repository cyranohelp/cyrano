#!/usr/bin/env bash
# Usage: scripts/gnome-shell-tests/build-tests.sh [<cargo argument>...]
#
# Builds, on Linux, the tests that need GNOME Shell, without running them:
# those of the packages that packages.sh lists. scripts/gnome-shell-tests.sh
# runs it, and so does CI's QA on main, for its Rust cache.
set -euo pipefail
cd "$(dirname "$0")/../.."

source scripts/gnome-shell-tests/packages.sh

# The prebuilt libwebrtc of scripts/libwebrtc-pin.sh, verified.
LK_CUSTOM_WEBRTC=$(scripts/fetch-libwebrtc.sh)
export LK_CUSTOM_WEBRTC
package_arguments=()
for package in "${gnome_shell_test_packages[@]}"; do
    package_arguments+=(--package "$package")
done
cargo test --locked "${package_arguments[@]}" --test on_gnome_shell --no-run "$@"
