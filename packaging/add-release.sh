#!/usr/bin/env bash
# Usage: packaging/add-release.sh <downloads-directory> <version> <date> <installer>...
#
# Adds a release, with its installers under their versioned names, to the
# manifest of the releases, releases.json in the downloads directory, which it
# creates when it is not there yet. Then writes SHA256SUMS beside it, with the
# checksum of every file of every release in the manifest. A release already in
# the manifest is replaced. docs/releasing.md describes the manifest. Needs jq.
set -euo pipefail

downloads_directory=$1
version=$2
date=$3
shift 3

manifest_path="$downloads_directory/releases.json"
if [[ ! -f "$manifest_path" ]]; then
    echo '{ "releases": [] }' > "$manifest_path"
fi

files='[]'
for installer in "$@"; do
    name=$(basename "$installer")
    case "$name" in
        "Cyrano-$version.dmg")
            platform=macos format=dmg architecture=universal
            ;;
        "cyrano_${version}_"*.deb)
            platform=linux format=deb
            architecture=${name#"cyrano_${version}_"}
            architecture=${architecture%.deb}
            ;;
        "CyranoSetup-$version.exe")
            platform=windows format=exe architecture=x64
            ;;
        *)
            echo "$name is not an installer of version $version." >&2
            exit 1
            ;;
    esac
    sha256=$(shasum -a 256 "$installer" | cut -d ' ' -f 1)
    size=$(wc -c < "$installer" | tr -d ' ')
    files=$(jq --arg name "$name" --arg platform "$platform" --arg format "$format" \
        --arg architecture "$architecture" --argjson size "$size" --arg sha256 "$sha256" \
        '. + [{ name: $name, platform: $platform, format: $format, architecture: $architecture, size: $size, sha256: $sha256 }]' \
        <<< "$files")
done

# Newest first, by the numbers of the version.
updated_manifest=$(jq --arg version "$version" --arg date "$date" --argjson files "$files" \
    '.releases |= (map(select(.version != $version)) + [{ version: $version, date: $date, files: $files }]
        | sort_by(.version | split(".") | map(tonumber)) | reverse)' \
    "$manifest_path")
echo "$updated_manifest" > "$manifest_path"
jq --raw-output '.releases[].files[] | "\(.sha256)  \(.name)"' "$manifest_path" > "$downloads_directory/SHA256SUMS"
