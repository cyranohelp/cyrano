#!/usr/bin/env bash
# Usage: packaging/linux/export-public-key.sh <signing-key> <public-key>
#
# Writes the public key of the apt repository's signing key, an armored OpenPGP
# private key, to the public-key file, as the binary keyring that the package
# installs for apt's Signed-By. No file of this project holds the public key: a
# release derives it from the signing key's secret. Needs gpg.
set -euo pipefail

signing_key=$1
public_key=$2

GNUPGHOME=$(mktemp -d)
export GNUPGHOME
trap 'gpgconf --kill all; rm -rf "$GNUPGHOME"' EXIT

gpg --batch --quiet --import "$signing_key"
gpg --batch --export --export-options export-minimal > "$public_key"
