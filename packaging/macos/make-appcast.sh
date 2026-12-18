#!/usr/bin/env bash
# Usage: packaging/macos/make-appcast.sh <version> <dmg> <ed-signature> <downloads-url>
#
# Prints Sparkle's appcast of the release: one item, the disk image of the
# version, served at <downloads-url>/<the disk image's name>, with the EdDSA
# signature that Sparkle's sign_update printed for it. The desktop apps
# installed check it every hour, and install the release when it is newer than
# their own version. Sparkle needs only the latest release, so the appcast
# names no other.
set -euo pipefail

version=$1
dmg=$2
ed_signature=$3
downloads_url=$4

if [[ ! "$ed_signature" =~ ^[A-Za-z0-9+/]{86}==$ ]]; then
    echo "make-appcast: '$ed_signature' is not the base64 of an Ed25519 signature." >&2
    exit 1
fi

packaging="$(cd "$(dirname "$0")" && pwd)"
# The value that follows the key in the Info.plist: Sparkle offers the release
# to no older macOS, which could not run it.
minimum_system_version=$(awk '/<key>LSMinimumSystemVersion<\/key>/ { getline; gsub(/.*<string>|<\/string>.*/, ""); print; exit }' \
    "$packaging/Info.plist")
dmg_name=$(basename "$dmg")
dmg_size=$(wc -c < "$dmg" | tr -d ' ')
publication_date=$(LC_ALL=C date -u '+%a, %d %b %Y %H:%M:%S +0000')

cat << EOF
<?xml version="1.0" encoding="utf-8"?>
<rss version="2.0" xmlns:sparkle="http://www.andymatuschak.org/xml-namespaces/sparkle">
  <channel>
    <title>Cyrano</title>
    <item>
      <title>Cyrano $version</title>
      <pubDate>$publication_date</pubDate>
      <sparkle:version>$version</sparkle:version>
      <sparkle:shortVersionString>$version</sparkle:shortVersionString>
      <sparkle:minimumSystemVersion>$minimum_system_version</sparkle:minimumSystemVersion>
      <enclosure url="$downloads_url/$dmg_name" length="$dmg_size" type="application/x-apple-diskimage" sparkle:edSignature="$ed_signature"/>
    </item>
  </channel>
</rss>
EOF
