#!/usr/bin/env bash
# Usage: scripts/gnome-shell-tests/build-image.sh <docker|podman> <Ubuntu release>
#
# Builds the image of the GNOME Shell of an Ubuntu release, in which
# scripts/gnome-shell-tests.sh runs its tests, and prints its name.
set -euo pipefail
cd "$(dirname "$0")"

engine=$1
ubuntu_release=$2
image=localhost/cyrano-gnome-shell-tests:$ubuntu_release
"$engine" build --quiet --tag "$image" --build-arg "BASE=docker.io/library/ubuntu:$ubuntu_release" \
    --file Containerfile . > /dev/null
echo "$image"
