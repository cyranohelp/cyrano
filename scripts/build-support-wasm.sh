#!/usr/bin/env bash
# The support app's bindings of the support protocol, `cyrano-support-wasm`:
# built in release for wasm32-unknown-unknown, then turned by wasm-bindgen
# into an ES module for the web, `cyrano_support_wasm.js` with its `.wasm` and
# its `.d.ts`, in the output directory.
#
# wasm-bindgen's command-line tool must be exactly the version of the
# wasm-bindgen crate in Cargo.lock: mise.toml pins it, and `mise install`
# installs it.
set -euo pipefail

if [ "$#" -ne 1 ]; then
    echo "usage: $0 <output-dir>" >&2
    exit 1
fi
mkdir -p "$1"
output_directory=$(cd "$1" && pwd)
cd "$(dirname "$0")/.."

# The toolchain of rust-toolchain.toml, which the workspace's other builds
# never need for WebAssembly: the target is added here, once.
rustup target add wasm32-unknown-unknown > /dev/null
cargo build --release --package cyrano-support-wasm --target wasm32-unknown-unknown
mise exec -- wasm-bindgen --target web --out-dir "$output_directory" \
    target/wasm32-unknown-unknown/release/cyrano_support_wasm.wasm
