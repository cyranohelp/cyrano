#!/usr/bin/env bash
# Usage: packaging/linux/make-apt-repository.sh <signing-key> <output-directory> <deb>...
#
# Makes in the output directory the files of a release of Cyrano's apt
# repository, which cyrano.sources sets up: the packages under pool/, and under
# dists/stable/ the index of each of their architectures, signed with the
# signing key, an armored OpenPGP private key. A release uploads them over the
# previous release's: the pool keeps every earlier package, and the indexes name
# only the new ones, which is all that `apt upgrade` needs. The indexes are also
# kept under by-hash/ names, which never change, so that a client reading a new
# InRelease never gets an index older than it. Needs apt-ftparchive (package
# apt-utils), dpkg-deb and gpg.
set -euo pipefail

signing_key=$1
output_directory=$2
shift 2

# Read first, and once: the signing key may be a pipe.
GNUPGHOME=$(mktemp -d)
export GNUPGHOME
trap 'gpgconf --kill all; rm -rf "$GNUPGHOME"' EXIT
gpg --batch --quiet --import "$signing_key"

mkdir -p "$output_directory/pool/main/c/cyrano"
cp "$@" "$output_directory/pool/main/c/cyrano/"
architectures=$(for deb in "$@"; do dpkg-deb --field "$deb" Architecture; done | sort -u | tr '\n' ' ')
cd "$output_directory"

# SHA-256 and SHA-512 only: apt trusts neither MD5 nor SHA-1.
checksum_options=(-o APT::FTPArchive::MD5=false -o APT::FTPArchive::SHA1=false)
for architecture in $architectures; do
    index_directory="dists/stable/main/binary-$architecture"
    mkdir -p "$index_directory"
    apt-ftparchive "${checksum_options[@]}" --arch "$architecture" packages pool/main > "$index_directory/Packages"
    gzip -9 --no-name --keep "$index_directory/Packages"
    xz --keep "$index_directory/Packages"
done

# Written apart first: apt-ftparchive would list a Release in the directory.
release_path=$(mktemp)
apt-ftparchive "${checksum_options[@]}" \
    -o APT::FTPArchive::DoByHash=true \
    -o APT::FTPArchive::Release::Origin=Cyrano \
    -o APT::FTPArchive::Release::Label=Cyrano \
    -o APT::FTPArchive::Release::Suite=stable \
    -o APT::FTPArchive::Release::Codename=stable \
    -o APT::FTPArchive::Release::Components=main \
    -o "APT::FTPArchive::Release::Architectures=${architectures% }" \
    release dists/stable > "$release_path"
mv "$release_path" dists/stable/Release

gpg --batch --yes --digest-algo SHA512 --clearsign --output dists/stable/InRelease dists/stable/Release
gpg --batch --yes --digest-algo SHA512 --armor --detach-sign --output dists/stable/Release.gpg dists/stable/Release
