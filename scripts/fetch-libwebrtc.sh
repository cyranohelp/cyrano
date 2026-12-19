#!/usr/bin/env bash
# Usage: scripts/fetch-libwebrtc.sh [<target>]
#
# Fetches the prebuilt libwebrtc that LiveKit's bindings link, for the Rust
# target given, or the host's, checks it against scripts/libwebrtc-pin.sh, and
# prints the absolute path of its directory, for LK_CUSTOM_WEBRTC, and nothing
# else on standard output. The QA, the tests and the releases build with it:
#
#   LK_CUSTOM_WEBRTC=$(scripts/fetch-libwebrtc.sh)
#   export LK_CUSTOM_WEBRTC
#
# Without LK_CUSTOM_WEBRTC, webrtc-sys's build script downloads the archive
# from the GitHub release of LiveKit's tag itself, with no checksum, and an
# asset of a release can be replaced under the same tag: the same Cargo.lock
# could then link other bytes into the desktop app. Here the archive must have
# its pinned SHA-256, or nothing is extracted from it, and the pinned tag must
# be the WEBRTC_TAG of the locked webrtc-sys-build, since the bindings no
# longer look at their own tag once LK_CUSTOM_WEBRTC is set.
#
# The verified archive stays in target/libwebrtc/<tag>/, and is checked again
# at each run; the directory is extracted from it again at each run, so that
# one restored from a cache, which no hash covers, is never used. Only within
# a run of scripts/qa/system-dependent-checks.sh, which names the directory it
# extracted in CYRANO_QA_VERIFIED_LIBWEBRTC_DIRECTORY, do the scripts it runs
# reuse that directory, for the same target, without checking the archive or
# extracting it again. Assign LK_CUSTOM_WEBRTC only when this script succeeds, never with
# `export LK_CUSTOM_WEBRTC=$(...)`, which ignores its failure: webrtc-sys's
# build script downloads into a directory that does not exist, unverified.
set -euo pipefail
cd "$(dirname "$0")/.."

source scripts/libwebrtc-pin.sh

fail() {
    echo "fetch-libwebrtc: $1" >&2
    exit 1
}

if [[ $# -gt 0 ]]; then
    target=$1
else
    target=$(rustc -vV | sed -n 's/^host: //p')
fi
# The name of the target in LiveKit's archives, as webrtc-sys-build's
# webrtc_triple() makes it: only the release builds, which it uses unless
# LK_DEBUG_WEBRTC is true.
case "$target" in
    aarch64-unknown-linux-gnu) webrtc_triple=linux-arm64-release ;;
    x86_64-unknown-linux-gnu) webrtc_triple=linux-x64-release ;;
    aarch64-apple-darwin) webrtc_triple=mac-arm64-release ;;
    x86_64-apple-darwin) webrtc_triple=mac-x64-release ;;
    x86_64-pc-windows-msvc) webrtc_triple=win-x64-release ;;
    *) fail "scripts/libwebrtc-pin.sh pins no libwebrtc for the target '$target'" ;;
esac

# The tag that the locked webrtc-sys-build downloads, and whose libwebrtc its
# bindings are written against.
# On Windows the paths are Windows's, whose backslashes JSON doubles: made
# forward slashes, which Git Bash and Windows both take.
webrtc_sys_build_manifests=$(cargo metadata --format-version 1 --locked |
    { grep -o '"manifest_path":"[^"]*webrtc-sys-build-[0-9][^"]*Cargo.toml"' || true; } |
    sed 's#\\\\#/#g' | { grep '/webrtc-sys-build-[0-9][^"/]*/Cargo.toml"$' || true; } | sort -u)
if [[ $(grep -c . <<< "$webrtc_sys_build_manifests") -ne 1 ]]; then
    fail "Cargo.lock does not lock one webrtc-sys-build of crates.io: check how libwebrtc's bindings find libwebrtc now, and this script against it"
fi
webrtc_sys_build_directory=$(dirname "$(sed 's/^"manifest_path":"//; s/"$//' <<< "$webrtc_sys_build_manifests")")
locked_tag=$(sed -n 's/^pub const WEBRTC_TAG: &str = "\(.*\)";$/\1/p' "$webrtc_sys_build_directory/src/lib.rs")
if [[ -z "$locked_tag" ]]; then
    fail "found no WEBRTC_TAG in $webrtc_sys_build_directory/src/lib.rs: check how this webrtc-sys-build finds libwebrtc, and this script against it"
fi
if [[ "$locked_tag" != "$libwebrtc_tag" ]]; then
    fail "Cargo.lock locks $(basename "$webrtc_sys_build_directory"), whose bindings are written against libwebrtc $locked_tag, but scripts/libwebrtc-pin.sh pins $libwebrtc_tag: pin $locked_tag and the SHA-256 of each of its archives there, as docs/releasing.md says in its section libwebrtc"
fi

archive_name=webrtc-$webrtc_triple.zip
pinned_sha256=$(awk -v archive_name="$archive_name" '$2 == archive_name { print $1 }' <<< "$libwebrtc_archive_sha256s")
if [[ ! "$pinned_sha256" =~ ^[0-9a-f]{64}$ ]]; then
    fail "scripts/libwebrtc-pin.sh pins no SHA-256 for $archive_name"
fi
archive_url=https://github.com/livekit/rust-sdks/releases/download/$libwebrtc_tag/$archive_name
# In Git Bash on Windows, a path that Windows programs read too, such as
# webrtc-sys's build script, which takes LK_CUSTOM_WEBRTC as it is: C:/a/b
# rather than Git Bash's /c/a/b, which only its own programs understand.
if command -v cygpath > /dev/null; then
    repository_directory=$(cygpath --mixed "$PWD")
else
    repository_directory=$PWD
fi
archive_directory=$repository_directory/target/libwebrtc/$libwebrtc_tag
archive=$archive_directory/$archive_name
# Named after the pin too, so that LK_CUSTOM_WEBRTC changes with it, and cargo
# builds the bindings again: it watches the variable, not the files.
library_directory=$archive_directory/$webrtc_triple-${pinned_sha256:0:12}

# Set by scripts/qa/system-dependent-checks.sh, for the scripts it runs, to the
# directory that this script extracted in the same run of the QA, from the
# archive it verified; never LK_CUSTOM_WEBRTC, which a developer may export with
# a directory that no run checked. Reused only if it is the one of this target and this pin, which
# its name holds, and if it still exists: webrtc-sys's build script downloads
# into a LK_CUSTOM_WEBRTC that does not, unverified. Otherwise this run fetches
# and verifies its own.
if [[ "${CYRANO_QA_VERIFIED_LIBWEBRTC_DIRECTORY:-}" == "$library_directory" && -d "$library_directory" ]]; then
    echo "fetch-libwebrtc: $webrtc_triple of $libwebrtc_tag is the one the QA verified" >&2
    echo "$library_directory"
    exit 0
fi

sha256_of() {
    if command -v sha256sum > /dev/null; then
        sha256sum "$1"
    else
        shasum -a 256 "$1"
    fi | cut -d ' ' -f 1
}

mkdir -p "$archive_directory"
work_directory=$(mktemp -d "$archive_directory/.fetch.XXXXXX")
trap 'rm -rf "$work_directory"' EXIT

if [[ -f "$archive" && "$(sha256_of "$archive")" == "$pinned_sha256" ]]; then
    echo "fetch-libwebrtc: $archive_name of $libwebrtc_tag is here, verified" >&2
else
    # Whatever is there no longer matches the pin, as after a re-pin.
    rm -f "$archive"
    echo "fetch-libwebrtc: downloading $archive_name of $libwebrtc_tag" >&2
    curl --fail --silent --show-error --location --proto '=https' --proto-redir '=https' --retry 3 \
        --output "$work_directory/$archive_name" "$archive_url"
    downloaded_sha256=$(sha256_of "$work_directory/$archive_name")
    if [[ "$downloaded_sha256" != "$pinned_sha256" ]]; then
        # The trap deletes the download.
        fail "$archive_url has the SHA-256 $downloaded_sha256, not the $pinned_sha256 that scripts/libwebrtc-pin.sh pins: LiveKit replaced the asset, or the download was tampered with. Nothing was extracted. Find out which before pinning another."
    fi
    mv "$work_directory/$archive_name" "$archive"
fi

echo "fetch-libwebrtc: extracting it" >&2
# The archive's one directory, named after the triple, holds what
# LK_CUSTOM_WEBRTC names: include/, lib/, webrtc.ninja and
# desktop_capture.ninja. -o overwrites without asking: on a Mac's
# case-insensitive file system, pairs of netfilter headers in the sysroots of a
# Linux archive, which the build does not read, differ only in case, and the
# later replaces the earlier, as in webrtc-sys's own extraction.
if command -v unzip > /dev/null; then
    unzip -o -q "$archive" -d "$work_directory/extracted"
else
    # Git Bash on Windows has no unzip: Windows's own tar, bsdtar, reads zip
    # archives.
    mkdir "$work_directory/extracted"
    "$(cygpath -u "$SYSTEMROOT")/System32/tar.exe" -xf "$archive" -C "$work_directory/extracted"
fi
rm -rf "$library_directory"
mv "$work_directory/extracted/$webrtc_triple" "$library_directory"
echo "$library_directory"
