# shellcheck shell=bash
# The prebuilt libwebrtc that scripts/fetch-libwebrtc.sh fetches for the QA,
# the tests and the releases: the tag of LiveKit's release, which must be the
# WEBRTC_TAG of the webrtc-sys-build that Cargo.lock locks, and the SHA-256 of
# the archive of each target that something here builds for, as
# `shasum -a 256` prints it:
#
# - linux-arm64: the build of the tests that need GNOME Shell, in a container,
#   on a Mac with Apple Silicon;
# - linux-x64: CI's Ubuntu runners, and the release's .deb;
# - mac-arm64: the developer's Mac, GitHub's macOS runners, and the release's
#   universal app;
# - mac-x64: the release's universal app;
# - win-x64: CI's Windows runners, and the release's setup program.
#
# docs/releasing.md says how to pin another.
libwebrtc_tag=webrtc-a6e4448
libwebrtc_archive_sha256s="
a64d2f14e125e51ceb7a855527401df0d3fce21772c67e2aef95afff0caebdf3  webrtc-linux-arm64-release.zip
f132b5744dc5b3d0a4a5cf5e06b8331a0a71fc955e73901cacb9f0ca027031fa  webrtc-linux-x64-release.zip
60a360bf5789ba95d3291b5f6686c4356cf64592f4bd41373ee59c6f45044546  webrtc-mac-arm64-release.zip
201fcf2792e0a76bb8a33d3d64f455fbb1984b1da48dadb3ae812352966f229a  webrtc-mac-x64-release.zip
464c2aff2ff84f78e08c205a21cff82ef093a2532cf0bd800bb34347a0f0360c  webrtc-win-x64-release.zip
"
