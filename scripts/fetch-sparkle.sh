#!/usr/bin/env bash
# Usage: scripts/fetch-sparkle.sh
#
# Fetches the release of Sparkle that scripts/sparkle-pin.sh pins, checks its
# archive against the pin, and prints the absolute path of the directory
# extracted from it, which holds Sparkle.framework and bin/sign_update, and
# nothing else on standard output.
#
# An asset of a GitHub release can be replaced under the same tag: here the
# archive must have its pinned SHA-256, or nothing is extracted from it. The
# verified archive stays in target/sparkle/<version>/, and is checked again at
# each run; the directory is extracted from it again at each run, so that one
# restored from a cache, which no hash covers, is never used.
set -euo pipefail
cd "$(dirname "$0")/.."

source scripts/sparkle-pin.sh

fail() {
    echo "fetch-sparkle: $1" >&2
    exit 1
}

archive_name=Sparkle-$sparkle_version.tar.xz
archive_url=https://github.com/sparkle-project/Sparkle/releases/download/$sparkle_version/$archive_name
archive_directory=$PWD/target/sparkle/$sparkle_version
archive=$archive_directory/$archive_name
extracted_directory=$archive_directory/Sparkle-${sparkle_archive_sha256:0:12}

mkdir -p "$archive_directory"
work_directory=$(mktemp -d "$archive_directory/.fetch.XXXXXX")
trap 'rm -rf "$work_directory"' EXIT

if [[ -f "$archive" && "$(shasum -a 256 "$archive" | cut -d ' ' -f 1)" == "$sparkle_archive_sha256" ]]; then
    echo "fetch-sparkle: $archive_name is here, verified" >&2
else
    # Whatever is there no longer matches the pin, as after a re-pin.
    rm -f "$archive"
    echo "fetch-sparkle: downloading $archive_name" >&2
    curl --fail --silent --show-error --location --proto '=https' --proto-redir '=https' --retry 3 \
        --output "$work_directory/$archive_name" "$archive_url"
    downloaded_sha256=$(shasum -a 256 "$work_directory/$archive_name" | cut -d ' ' -f 1)
    if [[ "$downloaded_sha256" != "$sparkle_archive_sha256" ]]; then
        # The trap deletes the download.
        fail "$archive_url has the SHA-256 $downloaded_sha256, not the $sparkle_archive_sha256 that scripts/sparkle-pin.sh pins: Sparkle replaced the asset, or the download was tampered with. Nothing was extracted. Find out which before pinning another."
    fi
    mv "$work_directory/$archive_name" "$archive"
fi

echo "fetch-sparkle: extracting it" >&2
mkdir "$work_directory/extracted"
tar -xJf "$archive" -C "$work_directory/extracted"
rm -rf "$extracted_directory"
mv "$work_directory/extracted" "$extracted_directory"
echo "$extracted_directory"
