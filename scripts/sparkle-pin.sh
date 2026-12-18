# shellcheck shell=bash
# The release of Sparkle that scripts/fetch-sparkle.sh fetches for the macOS
# app, which embeds its framework, and for the release, which signs the update
# with its sign_update: its version, and the SHA-256 of its archive
# Sparkle-<version>.tar.xz, as `shasum -a 256` prints it.
#
# docs/releasing.md says how to pin another.
sparkle_version=2.11.0
sparkle_archive_sha256=34940e60a4f8a0b1c3bcbb8a6ecc15a0708b55d0b667e9a3bfc732df354bb89e
