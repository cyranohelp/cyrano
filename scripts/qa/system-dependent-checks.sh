#!/usr/bin/env bash
# The checks of the QA whose result depends on the system, since the Rust
# crates compile different code on each: the check of the pinned libwebrtc
# against Cargo.lock (scripts/fetch-libwebrtc.sh), Clippy with warnings denied,
# and the Rust tests, with those that need a display on Linux and in CI.
# scripts/qa.sh runs them, and CI, on Ubuntu, on macOS and, in Git Bash, on
# Windows. The first fetch of libwebrtc needs the network.
set -euo pipefail
cd "$(dirname "$0")/../.."

echo "== libwebrtc"
# Every build below links the prebuilt libwebrtc of scripts/libwebrtc-pin.sh,
# verified, instead of the one that webrtc-sys's build script would download
# unverified.
LK_CUSTOM_WEBRTC=$(scripts/fetch-libwebrtc.sh)
export LK_CUSTOM_WEBRTC
# Verified by this run, unlike a LK_CUSTOM_WEBRTC that the developer exported:
# scripts/fetch-libwebrtc.sh, which the display tests below call again, reuses
# it for the same target instead of extracting the archive again.
CYRANO_QA_VERIFIED_LIBWEBRTC_DIRECTORY=$LK_CUSTOM_WEBRTC
export CYRANO_QA_VERIFIED_LIBWEBRTC_DIRECTORY
echo "== cargo clippy"
# wildcard_enum_match_arm: a match on one of our enums names every variant,
# so that a new one fails compilation until each match handles it.
cargo clippy --workspace --all-targets -- -D warnings -D clippy::wildcard_enum_match_arm
# The development secrets directory compiles only with its feature, which no
# release turns on.
cargo clippy --package cyrano-configuration --all-targets --features development-secrets -- -D warnings -D clippy::wildcard_enum_match_arm
echo "== cargo test"
cargo test --workspace
# On a developer's Mac or Windows PC they would move the pointer and cover the
# screen, and macOS would ask the terminal for permissions: `mise run
# test:display` runs them there on request.
if [[ "$(uname -s)" == Linux || -n "${CI:-}" ]]; then
    echo "== tests that need a display"
    scripts/display-tests.sh
else
    echo "== tests that need a display: skipped outside CI on macOS and Windows (mise run test:display runs them)"
fi
