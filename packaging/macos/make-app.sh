#!/usr/bin/env bash
# Usage: packaging/macos/make-app.sh <version> <binary> <signing-identity> <output-directory>
#
# Makes Cyrano.app in the output directory around the binary, and signs it with
# the hardened runtime. The signing identity is a Developer ID Application
# certificate's name, or "-" to sign ad hoc for a local check.
set -euo pipefail

version=$1
binary=$2
signing_identity=$3
output_directory=$4

packaging="$(cd "$(dirname "$0")" && pwd)"
repository="$packaging/../.."
app="$output_directory/Cyrano.app"
work_directory=$(mktemp -d)
trap 'rm -rf "$work_directory"' EXIT

rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$binary" "$app/Contents/MacOS/cyrano"
sed "s/@VERSION@/$version/g" "$packaging/Info.plist" > "$app/Contents/Info.plist"
plutil -lint "$app/Contents/Info.plist" > /dev/null
for strings_directory in "$packaging"/*.lproj; do
    cp -R "$strings_directory" "$app/Contents/Resources/"
    plutil -lint "$strings_directory/InfoPlist.strings" > /dev/null
done

# Each icon of the set, by the size of its PNG.
iconset="$work_directory/Cyrano.iconset"
mkdir "$iconset"
for icon in 16x16:16 16x16@2x:32 32x32:32 32x32@2x:64 128x128:128 128x128@2x:256 \
    256x256:256 256x256@2x:512 512x512:512 512x512@2x:1024; do
    cp "$repository/assets/icons/cyrano-icon-${icon#*:}.png" "$iconset/icon_${icon%:*}.png"
done
iconutil --convert icns --output "$app/Contents/Resources/Cyrano.icns" "$iconset"

# The bundle holds no nested code, so signing it signs its one executable.
codesign --force --options runtime --timestamp --entitlements "$packaging/Cyrano.entitlements" \
    --sign "$signing_identity" "$app"
codesign --verify --deep --strict "$app"
