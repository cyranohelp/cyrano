#!/usr/bin/env bash
# Usage: packaging/macos/make-dmg.sh <version> <app> <signing-identity> <output-directory>
#
# Makes Cyrano-<version>.dmg in the output directory, holding the app beside a
# link to Applications to drag it onto, signs it, and prints its path.
set -euo pipefail

version=$1
app=$2
signing_identity=$3
output_directory=$4

dmg="$output_directory/Cyrano-$version.dmg"
work_directory=$(mktemp -d)
trap 'rm -rf "$work_directory"' EXIT

ditto "$app" "$work_directory/Cyrano.app"
ln -s /Applications "$work_directory/Applications"
# hdiutil on GitHub's macOS runners at times fails with "Resource busy"
# (actions/runner-images#7522), and succeeds when tried again.
for attempt in 1 2 3; do
    if hdiutil create -volname Cyrano -srcfolder "$work_directory" -fs HFS+ -format UDZO -ov "$dmg" > /dev/null; then
        break
    fi
    if [ "$attempt" -eq 3 ]; then
        exit 1
    fi
    sleep 5
done

codesign --force --timestamp --sign "$signing_identity" "$dmg"
codesign --verify --strict "$dmg"
echo "$dmg"
