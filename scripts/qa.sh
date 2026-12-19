#!/usr/bin/env bash
# The Rust crates' formatting, the audits of the Rust crates' and the TypeScript
# packages' dependencies, the check of the pinned libwebrtc against Cargo.lock
# (scripts/fetch-libwebrtc.sh), Clippy with warnings denied, the architecture
# checks and the tests, with those that need a display on Linux and in CI, and
# those that need GNOME Shell on Linux, then the TypeScript packages' `pnpm qa`:
# formatting, lint, type checks, tests and builds. `mise run qa` runs it. The
# audits need the network, to fetch the RustSec advisory database and the npm
# registry's advisories, and so does the first fetch of libwebrtc.
set -euo pipefail
cd "$(dirname "$0")/.."

echo "== cargo fmt --check"
cargo fmt --all --check
echo "== cargo deny"
# Every crate of Cargo.lock against the RustSec advisories, and its licence and
# source against deny.toml's.
cargo deny check advisories licenses sources
echo "== pnpm audit"
# Every package of pnpm-lock.yaml, dev dependencies included, against the npm
# registry's advisories, but those that pnpm-workspace.yaml ignores, and says
# why.
pnpm audit
echo "== libwebrtc"
# Every build below links the prebuilt libwebrtc of scripts/libwebrtc-pin.sh,
# verified, instead of the one that webrtc-sys's build script would download
# unverified.
LK_CUSTOM_WEBRTC=$(scripts/fetch-libwebrtc.sh)
export LK_CUSTOM_WEBRTC
# Verified by this run, unlike a LK_CUSTOM_WEBRTC that the developer exported:
# scripts/fetch-libwebrtc.sh, which the display tests and the GNOME Shell tests
# below call again, reuses it for the same target instead of extracting the
# archive again.
CYRANO_QA_VERIFIED_LIBWEBRTC_DIRECTORY=$LK_CUSTOM_WEBRTC
export CYRANO_QA_VERIFIED_LIBWEBRTC_DIRECTORY
echo "== cargo clippy"
# wildcard_enum_match_arm: a match on one of our enums names every variant,
# so that a new one fails compilation until each match handles it.
cargo clippy --workspace --all-targets -- -D warnings -D clippy::wildcard_enum_match_arm
# The development secrets directory compiles only with its feature, which no
# release turns on.
cargo clippy --package cyrano-configuration --all-targets --features development-secrets -- -D warnings -D clippy::wildcard_enum_match_arm
echo "== architecture checks"
scripts/check-architecture.sh
echo "== benchmark check"
# The site's build paints the imported benchmark's scene images, which it
# refuses once a case or a screenshot has changed since the benchmark's run:
# checked here, so that such a change fails its pull request, not the
# deployment.
if [[ -f packages/site/src/benchmarks/benchmark.json ]]; then
    cargo run --quiet --package cyrano-guidance-evals -- --check-benchmark packages/site/src/benchmarks/benchmark.json
fi
echo "== cargo test"
cargo test --workspace
# On a developer's Mac they would move the pointer and cover the screen, and
# macOS would ask the terminal for permissions: `mise run test:display` runs
# them there on request.
if [[ "$(uname -s)" == Linux || -n "${CI:-}" ]]; then
    echo "== tests that need a display"
    scripts/display-tests.sh
else
    echo "== tests that need a display: skipped outside CI on macOS (mise run test:display runs them)"
fi
# In containers of GNOME Shell, with Podman or Docker: on macOS the QA leaves
# them to `mise run test:gnome-shell`, as it leaves the display tests.
if [[ "$(uname -s)" == Linux ]]; then
    echo "== tests that need GNOME Shell"
    scripts/gnome-shell-tests.sh
else
    echo "== tests that need GNOME Shell: skipped on macOS (mise run test:gnome-shell runs them)"
fi
echo "== TypeScript packages: pnpm qa"
pnpm install --frozen-lockfile --silent
pnpm qa
