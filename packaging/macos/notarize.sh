#!/usr/bin/env bash
# Usage: packaging/macos/notarize.sh <app-or-dmg>
#
# Has Apple notarize a signed app or disk image, then staples the ticket to it,
# so that Gatekeeper accepts it offline. Reads the App Store Connect API key from
# APPLE_API_KEY_PATH, APPLE_API_KEY_ID and APPLE_API_ISSUER.
set -euo pipefail

notarized_path=$1

# notarytool takes a disk image as it is, and an app only zipped.
submission_path=$notarized_path
if [ -d "$notarized_path" ]; then
    work_directory=$(mktemp -d)
    trap 'rm -rf "$work_directory"' EXIT
    submission_path="$work_directory/$(basename "$notarized_path").zip"
    ditto -c -k --sequesterRsrc --keepParent "$notarized_path" "$submission_path"
fi

notary_credentials=(--key "$APPLE_API_KEY_PATH" --key-id "$APPLE_API_KEY_ID" --issuer "$APPLE_API_ISSUER")
# A rejected submission is told apart by its status, below, to print its log.
submission_output=$(xcrun notarytool submit "$submission_path" --wait "${notary_credentials[@]}") || true
echo "$submission_output"
if ! grep -q '^ *status: Accepted' <<< "$submission_output"; then
    submission_id=$(awk '/^ *id: / { print $2; exit }' <<< "$submission_output")
    xcrun notarytool log "$submission_id" "${notary_credentials[@]}"
    exit 1
fi
xcrun stapler staple "$notarized_path"
