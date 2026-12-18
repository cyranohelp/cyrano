#!/usr/bin/env bash
# Usage: packaging/macos/make-app.sh <version> <binary> <signing-identity> <sparkle-directory> <sparkle-public-key> <output-directory>
#
# Makes Cyrano.app in the output directory around the binary, with the
# Sparkle.framework of the Sparkle directory that scripts/fetch-sparkle.sh
# prints, and signs it with the hardened runtime. The signing identity is a
# Developer ID Application certificate's name, or "-" to sign ad hoc for a
# local check. The Sparkle public key, which
# packaging/macos/sparkle-public-key.swift derives, is the one whose private
# key signs the updates that the app installs; "-" leaves it out, for an app
# signed ad hoc, which cannot load Sparkle anyway.
set -euo pipefail

version=$1
binary=$2
signing_identity=$3
sparkle_directory=$4
sparkle_public_key=$5
output_directory=$6

if [[ "$sparkle_public_key" != - && ! "$sparkle_public_key" =~ ^[A-Za-z0-9+/]{43}=$ ]]; then
    echo "make-app: '$sparkle_public_key' is not the base64 of a 32-byte Ed25519 public key." >&2
    exit 1
fi

packaging="$(cd "$(dirname "$0")" && pwd)"
repository="$packaging/../.."
app="$output_directory/Cyrano.app"
work_directory=$(mktemp -d)
trap 'rm -rf "$work_directory"' EXIT

rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$binary" "$app/Contents/MacOS/cyrano"
sed "s/@VERSION@/$version/g" "$packaging/Info.plist" > "$app/Contents/Info.plist"
if [[ "$sparkle_public_key" != - ]]; then
    plutil -insert SUPublicEDKey -string "$sparkle_public_key" "$app/Contents/Info.plist"
fi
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

# Sparkle's XPC services serve only sandboxed apps, which Cyrano is not.
mkdir "$app/Contents/Frameworks"
sparkle_framework="$app/Contents/Frameworks/Sparkle.framework"
ditto "$sparkle_directory/Sparkle.framework" "$sparkle_framework"
rm -rf "$sparkle_framework/XPCServices" "$sparkle_framework/Versions/B/XPCServices"

# Nested code first, from the inside out, as Sparkle's documentation signs it:
# signing the app then seals the framework's signature into its own.
for nested_code in "$sparkle_framework/Versions/B/Autoupdate" "$sparkle_framework/Versions/B/Updater.app" \
    "$sparkle_framework"; do
    codesign --force --options runtime --timestamp --sign "$signing_identity" "$nested_code"
done
codesign --force --options runtime --timestamp --entitlements "$packaging/Cyrano.entitlements" \
    --sign "$signing_identity" "$app"
codesign --verify --deep --strict "$app"
