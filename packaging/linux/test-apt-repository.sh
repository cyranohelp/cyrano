#!/usr/bin/env bash
# Usage: packaging/linux/test-apt-repository.sh
#
# Tests Cyrano's apt repository apart from a release, as a user meets it: with
# a throwaway signing key and a stand-in for the desktop app's binary, makes the
# packages of versions 1.0.0 and 1.0.1 and publishes them one after the other
# as releases do, serving https://cyrano.help/downloads/apt from this machine.
# In a clean Ubuntu 24.04 container, version 1.0.0, installed by hand, must
# become 1.0.1 through `apt update` and `apt upgrade`; removing it must then
# leave `apt update` working. Needs Docker, gpg, apt-ftparchive (package
# apt-utils), dpkg-dev, openssl, python3, curl, and sudo to serve on port 443.
set -euo pipefail

packaging=$(cd "$(dirname "$0")" && pwd)
work_directory=$(mktemp -d)
container=cyrano-apt-repository-test
server_pid=
cleanup() {
    docker rm --force "$container" > /dev/null 2>&1 || true
    if [[ -n "$server_pid" ]]; then
        sudo kill "$server_pid" || true
    fi
    rm -rf "$work_directory"
}
trap cleanup EXIT

echo "== Making the throwaway signing key, as docs/releasing.md makes the real one"
key_home="$work_directory/gnupg"
mkdir -m 700 "$key_home"
GNUPGHOME="$key_home" gpg --batch --quiet --passphrase '' \
    --quick-generate-key "Cyrano test <test@cyrano.help>" rsa4096 sign 1d
GNUPGHOME="$key_home" gpg --batch --armor --export-secret-keys > "$work_directory/signing-key.asc"
GNUPGHOME="$key_home" gpgconf --kill all

echo "== Making the packages of versions 1.0.0 and 1.0.1"
"$packaging/export-public-key.sh" "$work_directory/signing-key.asc" "$work_directory/cyrano-archive-keyring.gpg"
for version in 1.0.0 1.0.1; do
    # Any small binary that dpkg-shlibdeps can read stands in for the desktop app.
    "$packaging/make-deb.sh" "$version" /usr/bin/true "$work_directory/debs" \
        "$work_directory/cyrano-archive-keyring.gpg" > /dev/null
done

# As a release does: makes the repository's files for the version, then copies
# them over those already served, which it never deletes.
served_repository="$work_directory/site/downloads/apt"
mkdir -p "$served_repository"
publish() {
    local version=$1
    "$packaging/make-apt-repository.sh" "$work_directory/signing-key.asc" "$work_directory/release-$version" \
        "$work_directory/debs/cyrano_${version}_amd64.deb"
    cp -R "$work_directory/release-$version/." "$served_repository/"
}

echo "== Publishing version 1.0.0 at https://cyrano.help/downloads/apt"
publish 1.0.0
find "$served_repository" -type f | sort
cat "$served_repository/dists/stable/InRelease"
openssl req -x509 -newkey rsa:2048 -nodes -days 1 -subj /CN=cyrano.help \
    -addext subjectAltName=DNS:cyrano.help \
    -keyout "$work_directory/server.key" -out "$work_directory/server.crt" 2> /dev/null
server_code='
import functools, http.server, ssl, sys
root, certificate, key = sys.argv[1:4]
handler = functools.partial(http.server.SimpleHTTPRequestHandler, directory=root)
server = http.server.ThreadingHTTPServer(("127.0.0.1", 443), handler)
context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
context.load_cert_chain(certificate, key)
server.socket = context.wrap_socket(server.socket, server_side=True)
server.serve_forever()
'
sudo python3 -c "$server_code" "$work_directory/site" "$work_directory/server.crt" "$work_directory/server.key" &
server_pid=$!
for _ in $(seq 50); do
    if curl --silent --fail --output /dev/null --cacert "$work_directory/server.crt" \
        --resolve cyrano.help:443:127.0.0.1 https://cyrano.help/downloads/apt/dists/stable/InRelease; then
        break
    fi
    sleep 0.2
done

echo "== Installing version 1.0.0 by hand in a clean Ubuntu 24.04"
docker run --detach --name "$container" --network host \
    --volume "$work_directory/debs:/debs:ro" \
    --volume "$work_directory/server.crt:/usr/local/share/ca-certificates/cyrano-test.crt:ro" \
    ubuntu:24.04 sleep infinity > /dev/null
in_container() {
    docker exec --env DEBIAN_FRONTEND=noninteractive "$container" "$@"
}
# The container reaches this machine's server under the repository's name.
in_container sh -c 'echo "127.0.0.1 cyrano.help" >> /etc/hosts'
in_container apt-get update --quiet
in_container apt-get install --quiet --yes --no-install-recommends ca-certificates > /dev/null
in_container update-ca-certificates > /dev/null
in_container apt-get install --quiet --yes --no-install-recommends /debs/cyrano_1.0.0_amd64.deb
in_container apt update --error-on=any
in_container apt-cache policy cyrano

echo "== Publishing version 1.0.1, then apt update && apt upgrade"
publish 1.0.1
in_container apt update --error-on=any
in_container apt upgrade --yes
# shellcheck disable=SC2016 # dpkg-query's field, not the shell's variable.
installed_version=$(in_container dpkg-query --show --showformat '${Version}' cyrano)
if [[ "$installed_version" != 1.0.1 ]]; then
    echo "apt upgrade left version $installed_version installed, not 1.0.1." >&2
    exit 1
fi

echo "== Removing the package, then apt update"
in_container apt-get remove --quiet --yes cyrano
in_container test ! -e /etc/apt/sources.list.d/cyrano.sources
in_container apt update --error-on=any

echo "== Passed"
