#!/usr/bin/env bash
# Prepares the release of the desktop app's version <version>, and pushes it:
#
#   scripts/release.sh <version>
#
# On a clean `main` equal to `origin/main`, it sets <version> as the
# workspace's version, writes the snapshot of the protocol that the released
# desktop apps speak, runs the QA, commits `Release <version>`, tags it
# `v<version>`, and pushes `main` and the tag at once. The tag's workflow,
# push-tag.yml, deploys the commit and publishes the installers. `mise run release <version>` runs it. See
# docs/releasing.md.
set -euo pipefail
cd "$(dirname "$0")/.."

if [ "$#" -ne 1 ]; then
    echo "usage: $0 <version>" >&2
    exit 2
fi
version=$1
tag="v$version"
snapshot_path=crates/cloud-protocol/released-protocol.json

fail() {
    echo "release: $1" >&2
    exit 1
}

# Numbers only: macOS takes nothing else as an app's version.
if ! printf '%s' "$version" | grep -Eq '^[0-9]+\.[0-9]+\.[0-9]+$'; then
    fail "the version must be <major>.<minor>.<patch>, numbers only, not $version"
fi
if [ "$(git symbolic-ref --quiet --short HEAD || true)" != main ]; then
    fail "release from the branch main"
fi
if [ -n "$(git status --porcelain)" ]; then
    fail "the working tree has changes: commit or stash them first"
fi
git fetch --quiet origin main
if [ "$(git rev-parse HEAD)" != "$(git rev-parse origin/main)" ]; then
    fail "main is not origin/main: pull or push first"
fi
if git rev-parse --quiet --verify "refs/tags/$tag" >/dev/null || [ -n "$(git ls-remote --tags origin "refs/tags/$tag")" ]; then
    fail "the tag $tag exists already"
fi
current_version=$(awk -F'"' '/^\[workspace.package\]/ { in_package = 1 } in_package && /^version/ { print $2; exit }' Cargo.toml)
if [ "$(printf '%s\n%s\n' "$current_version" "$version" | sort -V | tail -n 1)" != "$version" ] || [ "$current_version" = "$version" ]; then
    fail "$version is not above the workspace's version, $current_version"
fi

trap 'echo "release: stopped before the commit; git restore Cargo.toml Cargo.lock $snapshot_path undoes the changes" >&2' ERR

echo "== the workspace's version: $current_version -> $version"
perl -0pi -e 's/(\[workspace\.package\]\nversion = ")[^"]*(")/${1}'"$version"'${2}/' Cargo.toml
if ! grep -q "^version = \"$version\"$" Cargo.toml; then
    fail "Cargo.toml's [workspace.package] does not start with its version"
fi
cargo update --workspace --quiet

echo "== the snapshot of the released protocol"
CYRANO_WRITE_PROTOCOL_SNAPSHOT=1 cargo test --quiet -p cyrano-cloud-protocol released_desktop_app_compatibility

echo "== QA"
mise run qa

git add Cargo.toml Cargo.lock "$snapshot_path"
git commit --quiet -m "Release $version"
git tag -a "$tag" -m "Cyrano $version"
trap - ERR
# Both or neither: the workflow of main leaves a tagged commit to the tag's.
git push --atomic origin main "$tag"
echo "release: pushed main and $tag. The workflow of the tag deploys the commit and publishes the installers."
