#!/usr/bin/env bash
# Usage: packaging/linux/install-gnome-shell-extension.sh <root>
#
# Installs Cyrano's GNOME Shell extension under <root>, for every user, where
# GNOME Shell looks for the extensions of the system, and prints its directory.
# make-deb.sh installs it in the package, and scripts/gnome-shell-tests.sh in
# the GNOME Shell that its tests run in, so that they test what the package
# installs.
set -euo pipefail

root=$1

extension="$(cd "$(dirname "$0")/../.." && pwd)/crates/requirement-implementations/gnome-shell-pointer-observer/gnome-shell-extension"
# GNOME Shell finds an extension by its directory, named after its UUID.
uuid=$(sed -n 's/^ *"uuid": "\(.*\)",$/\1/p' "$extension/metadata.json")
extension_directory="$root/usr/share/gnome-shell/extensions/$uuid"
# Without GNU install's -D, which macOS's lacks: the GNOME Shell tests install
# it there too.
install -d "$extension_directory"
install -m 644 "$extension/metadata.json" "$extension/extension.js" "$extension_directory"
echo "$extension_directory"
