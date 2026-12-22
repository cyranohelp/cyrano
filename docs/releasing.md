# Releasing

Deploying and releasing are separate:

1. A deployment is the whole CDK app, the infrastructure, the site, the relay
   server and the support app, from one commit to the stage `production`. Every
   push to `main` makes one: see
   [`infrastructure.md`](infrastructure.md#deploying). The site has no version:
   the commit names it. Every page of the site names its own in
   `<meta name="cyrano-commit">`, and GitHub's environment `production` lists
   every deployment with its commit. Cyrano's server and back office are not in
   this repository, and not deployed until Cyrano's service opens.
2. A release is the desktop app's installers, from a tag `v<version>` on `main`.
   Its workflow deploys its commit too, as a push of `main` would, before it
   publishes the installers. Only the desktop app has a version: its settings
   window shows it under the logo, and it sends it in the `User-Agent` of every
   request. A change to the site is a merge, with no release.

## Releasing a version

On a clean `main` equal to `origin/main`:

```sh
mise run release 0.2.0
```

[`scripts/release.sh`](../scripts/release.sh) sets the workspace version in
`Cargo.toml` and `Cargo.lock`, writes the
[protocol snapshot](#the-protocol-snapshot) of the new version, runs
`mise run qa`, commits `Release <version>`, tags it `v<version>`, and pushes
`main` and the tag in one `git push --atomic`. If it stops before the commit,
`git restore Cargo.toml Cargo.lock crates/cloud-protocol/released-protocol.json`
undoes its changes.

The version must be `<major>.<minor>.<patch>`, numbers only: macOS takes nothing
else as an app's version. The workflow of `main` leaves the release commit to
the tag's, `.github/workflows/push-tag.yml`, which:

1. checks that the tag is `v<major>.<minor>.<patch>`, that it matches the
   workspace version of `Cargo.toml`, that the tagged commit is on `main`, and
   that the secrets `APT_SIGNING_KEY` and `SPARKLE_PRIVATE_KEY` are set, then
   runs the QA. That the tag is on `main` is checked, not enforced: AWS cannot
   see the branch of a tagged commit, so whoever may push a tag may release;
2. deploys the commit to production, as a push of `main` does, unless production
   already runs a later commit;
3. builds `Cyrano-<version>.dmg` on macOS, with a universal app signed with the
   hardened runtime, which embeds [Sparkle](#sparkle), the app and the disk
   image both notarized and stapled, and the [appcast](#automatic-updates) that
   offers it to the installed apps;
4. builds `cyrano_<version>_amd64.deb` on Ubuntu 24.04, which sets up the
   [apt repository](#apt-repository) with the public key of `APT_SIGNING_KEY`.
5. builds `CyranoSetup-<version>.exe`, the [setup program](#setup-program) for
   Windows, on Windows Server 2025, not signed. The three builds link the
   prebuilt [libwebrtc](#libwebrtc) that its pin verifies;
6. once the deployment is done, since the desktop app of the release may need
   what its commit changed in the relay server,
   [attests the provenance](#provenance) of the three, then uploads them to the
   downloads bucket, under their versioned names and under `Cyrano.dmg`,
   `cyrano_amd64.deb` and `CyranoSetup.exe`, which the site links to, adds the
   `.deb` to the apt repository, uploads the appcast, then uploads the
   [manifest of the releases and their checksums](#downloads) with this release
   added: they are live at `https://cyrano.help/downloads/<name>` as soon as the
   job ends;
7. creates a draft release of the tag, with notes generated from the pull
   requests and no files: the installers live in the downloads bucket only. Edit
   the notes and publish it on GitHub.

To run a failed release again, re-run its failed jobs. If the draft release
already exists, delete it first. Running a release again replaces its entry in
the manifest. The publish job may not find an installer built by an earlier
attempt of the run: v0.3.0's found only the `.dmg` of its own attempt. Then
re-run the job that built the missing one, `gh run rerun --job <job id>`, which
builds it again and runs the publish job after it.

## The protocol snapshot

[`crates/cloud-protocol/released-protocol.json`](../crates/cloud-protocol/released-protocol.json)
is the protocol of the last release: for every route that the desktop app calls,
its method, its path, and the JSON Schemas of its request and of its answer. A
test of `cyrano-cloud-protocol`, which `mise run qa` runs, fails when a change
makes the server refuse a request that the released desktop app can send, or
send an answer that it cannot parse, and names an example. The error answers are
not compared: the desktop app takes a code it does not know for another error.

The release command writes the snapshot. To write it from the current types:

```sh
CYRANO_WRITE_PROTOCOL_SNAPSHOT=1 cargo test -p cyrano-cloud-protocol released_desktop_app_compatibility
```

A change to the cloud protocol breaks the installed desktop apps only on
purpose, through the minimum desktop app version, never through code that keeps
an old contract alive. A desktop app older than the minimum gets the error code
`desktop_app_outdated`, with HTTP 426, and tells its user to update Cyrano from
cyrano.help. On macOS it keeps running all the same, so that its
[automatic update](#automatic-updates) replaces it within the hour. Once a
release no longer needs the old behaviour, remove it from
`cyrano-cloud-protocol`. The snapshot of that release still describes what only
the older desktop apps used: if the compatibility test fails on it, check that
the release does not use it, and write the snapshot again in the same merge.

## The support protocol

The relay server and the support app deploy on every merge, ahead of the
installed desktop apps, so a change to the support protocol must keep the
released desktop apps working. Unlike the cloud protocol, it has no snapshot and
no minimum desktop app version: no test checks it.

## Downloads

`https://cyrano.help/downloads/` serves, besides the installers:

- `releases.json`, the manifest of the releases, from which the site can build a
  page of the releases and the desktop app can tell that a newer version is out;
- `SHA256SUMS`, the checksum of every file of every release in the manifest,
  under its versioned name, as `sha256sum` writes them. To check a download
  under a stable name, look its checksum up:
  `grep "$(sha256sum cyrano_amd64.deb | cut -c 1-64)" SHA256SUMS` names the
  version it is.

[`packaging/add-release.sh`](../packaging/add-release.sh) writes both. Once the
desktop app reads it, the manifest's shape is a contract with every desktop app
already installed: add fields, but never rename or remove one.

```json
{
  "releases": [
    {
      "version": "0.2.0",
      "date": "2026-12-10",
      "files": [
        {
          "name": "Cyrano-0.2.0.dmg",
          "platform": "macos",
          "format": "dmg",
          "architecture": "universal",
          "size": 18187815,
          "sha256": "<64 hexadecimal digits>"
        }
      ]
    }
  ]
}
```

- `releases` is ordered newest first, by version: the first is the latest.
- `version` is the tag without its `v`; `date` is the day of the release,
  `YYYY-MM-DD` in UTC.
- `name` is the file's versioned name, served at
  `https://cyrano.help/downloads/<name>` forever.
- `platform` is `macos`, `linux` or `windows`; `format` the installer's, `dmg`,
  `deb` or `exe`; `architecture` the one it runs on, `universal` for macOS,
  Debian's name (`amd64`) for a `.deb` and Windows's (`x64`) for the setup
  program. Each new kind of installer adds its values.
- `size` is in bytes.

The site's home page reads the manifest too: it offers the download of Windows
only once a release lists a file of the platform `windows`, since the site
deploys at every merge, before any release holds `CyranoSetup.exe`. Until then,
and for a visitor without scripts, Windows keeps its waiting list.

### Provenance

The release attests the provenance of the three installers, with GitHub's
artifact attestations: a statement, in SLSA's provenance format, that binds each
installer's SHA-256 to the run of `.github/workflows/push-tag.yml` that
published it, of the tag and its commit, on GitHub's hosted runners. A
short-lived certificate that Sigstore issued for that workflow signs it, and
Sigstore's public transparency log records it. The repository lists them under
its attestations. They cover the files as published, the disk image stapled,
from the first release after 0.11.0.

To verify a download, with the GitHub CLI, signed in, and the commit of the tag
from a clone of the repository; a download under a stable name takes its version
from `SHA256SUMS`, as above:

```sh
version=<version>
gh attestation verify "Cyrano-$version.dmg" --repo cyranohelp/cyrano \
    --signer-workflow cyranohelp/cyrano/.github/workflows/push-tag.yml \
    --source-ref "refs/tags/v$version" \
    --source-digest "$(git rev-parse "v$version^{commit}")" \
    --deny-self-hosted-runners
```

It proves that the file is the one that this workflow published from the tag's
commit, unchanged since: not built on another machine, nor replaced in the
downloads bucket. It does not prove that the build did only what the source
says: that rests on GitHub, its runner images, the actions that the workflow
uses, and the pinned [libwebrtc](#libwebrtc) and [Sparkle](#sparkle). And
whoever may push a tag `v*` may release.

## Setup program

[`packaging/windows/cyrano.iss`](../packaging/windows/cyrano.iss) is the setup
program for Windows, which Inno Setup compiles: it installs the desktop app for
the user who runs it, with no administrator rights, in
`%LOCALAPPDATA%\Programs\Cyrano`, with a Start menu entry, an uninstaller under
Settings → Apps → Installed apps and the value `Cyrano` of the user's run key,
which starts it at login, then starts it. Over a running desktop app it closes
it first, and starts the new one at the end. The desktop app has no automatic
update on Windows yet: a user installs each release from the site.

`packaging/windows/install-inno-setup.ps1` installs the pinned Inno Setup, after
checking its installer's SHA-256 and signature, and
`packaging/windows/make-setup-program.ps1 <version> <cyrano.exe> <directory>`
makes the setup program. It is not signed: SmartScreen warns whoever opens it,
and Smart App Control, where it is on, blocks it. `scripts/windows-app-tests.sh`
installs, updates, smoke tests and uninstalls it, which CI runs whenever the
desktop app changes.

## Automatic updates

On macOS, the desktop app updates itself through
[Sparkle](https://sparkle-project.org). Every hour it reads
`https://cyrano.help/downloads/appcast.xml`, which names the latest release's
`Cyrano-<version>.dmg`. When the release is newer than its own version, it
downloads the disk image, checks it, and installs it while it is idle, which
quits it and starts the new version. It shows nothing on the way. Sparkle checks
the disk image before mounting it, and installs it only when the public key in
the app's `Info.plist` verifies its EdDSA signature, or when the disk image
carries a Developer ID signature of the installed app's team. Either suffices,
which lets the signing key change.

When the configuration's `update_installation` is `ask`, the app downloads
nothing until the user says yes: while it is idle, the panel offers the release,
"Install now" installs it as above, and "Later" offers it again a day later. The
tray menu installs it meanwhile. A desktop app that the server no longer serves
installs it without asking. The app does not read the appcast while a release
waits for the yes: the yes makes it read the appcast again, and install the
release that the appcast names then. A release held back meanwhile, as below,
does not install, nor does one that a newer release overtook.

The app updates only from `/Applications`, and only when the user may replace it
without an administrator's password. Otherwise the user installs each release by
hand, as on Linux without the apt repository.

[`packaging/macos/make-appcast.sh`](../packaging/macos/make-appcast.sh) writes
the appcast, with the signature that Sparkle's `sign_update` gives the disk
image. The appcast names the latest release only: once it is uploaded, every
installed app that is idle takes the release within the hour. Each release also
keeps its appcast as `appcast-<version>.xml`. To hold a release back from the
apps that have not taken it yet, copy the previous release's over `appcast.xml`,
then invalidate `/downloads/appcast.xml`:

```sh
aws s3 cp "s3://$DOWNLOADS_BUCKET_NAME/appcast-<previous version>.xml" "s3://$DOWNLOADS_BUCKET_NAME/appcast.xml" \
    --content-type "application/xml; charset=utf-8" --cache-control "public, max-age=300"
aws cloudfront create-invalidation --distribution-id "$SITE_DISTRIBUTION_ID" --paths /downloads/appcast.xml
```

Releases before automatic updates have no `appcast-<version>.xml`.

### Update signing key

`SPARKLE_PRIVATE_KEY` signs the updates: an Ed25519 seed, the base64 of 32
random bytes, as Sparkle's `generate_keys -x` exports it. Each release derives
the public key from it, with
[`packaging/macos/sparkle-public-key.swift`](../packaging/macos/sparkle-public-key.swift),
and writes it in the app's `Info.plist`: no file in this Git repository holds
it. Every installed app trusts the key of the release it came from.

It has two copies: the secret, and an offline one, in the password manager.
Create it with:

```sh
openssl rand -base64 32 > cyrano-sparkle-private-key.txt
gh secret set SPARKLE_PRIVATE_KEY --env release < cyrano-sparkle-private-key.txt
swift packaging/macos/sparkle-public-key.swift cyrano-sparkle-private-key.txt
```

Store the file's content in the password manager, with the public key that the
last command prints, then delete the file.

To replace a key that is lost or stolen, create a new one as above and release.
The installed apps cannot verify the release's EdDSA signature with their key,
and take it through its Developer ID signature instead; from then on they trust
the new key. A stolen key still lets whoever holds it, and can serve the
appcast, sign an update for the apps that have not taken that release yet.

## Apt repository

`https://cyrano.help/downloads/apt/` is an apt repository, with the suite
`stable` and the component `main`, for amd64. Every `.deb` installs
`/etc/apt/sources.list.d/cyrano.sources`, which points apt at it, and the
repository's public key, `/usr/share/keyrings/cyrano-archive-keyring.gpg`, which
the sources name in `Signed-By`: once a user installs the `.deb` by hand, the
system's updates bring every later release. Removing the package removes both.
Ubuntu's release upgrade disables the sources: installing the `.deb` by hand
again enables them.

[`packaging/linux/make-apt-repository.sh`](../packaging/linux/make-apt-repository.sh)
makes a release's files of the repository: the `.deb` under `pool/`, and the
indexes under `dists/stable/`, which name only that release's packages and which
`APT_SIGNING_KEY` signs. The publish job uploads them over the previous
release's: the pool first, then the indexes. The bucket keeps every earlier
package. The repository's public key is also at
`https://cyrano.help/downloads/apt/cyrano-archive-keyring.gpg`.

### Signing key

`APT_SIGNING_KEY` is the repository's signing key: an OpenPGP private key,
armored, without a passphrase. Each release derives the public key from it: no
file in this Git repository holds it. Every installation's apt trusts only that
key, and only until it expires. Losing it, or letting it expire, means every
user installs the `.deb` by hand again.

It has two copies: the secret, which nobody can read back from GitHub, and an
offline one, in the password manager. Create it with [GnuPG](https://gnupg.org)
(`brew install gnupg`), in a home of its own:

```sh
export GNUPGHOME=$(mktemp -d)
gpg --batch --passphrase '' --quick-generate-key 'Cyrano <support@cyrano.help>' rsa4096 sign 10y
gpg --armor --export-secret-keys > cyrano-apt-signing-key.asc
gh secret set APT_SIGNING_KEY --env release < cyrano-apt-signing-key.asc
gpgconf --kill all && rm -rf "$GNUPGHOME" && unset GNUPGHOME
```

Store `cyrano-apt-signing-key.asc` in the password manager, with the key's
fingerprint (`gpg --show-keys cyrano-apt-signing-key.asc`), then delete the
file. `packaging/linux/test-apt-repository.sh` makes its throwaway key the same
way.

To extend the expiry, at least a year before it: in a new `GNUPGHOME`, import
the offline copy (`gpg --batch --import cyrano-apt-signing-key.asc`), run
`gpg --quick-set-expire <fingerprint> 10y`, export it again as above, set the
secret and replace the offline copy, then release. The `.deb` carries the
extended public key, and each installation's next update installs it.

To replace a key that is lost or stolen, create a new one as above and release.
Installations cannot verify the new indexes, so they get no more updates until
their users install the `.deb` by hand again: tell them.

## Secrets and variables

The secrets of the GitHub environment `release`, which only the tags `v*` may
deploy to:

- `MACOS_CERTIFICATE_P12_BASE64` and `MACOS_CERTIFICATE_P12_PASSWORD`: a
  _Developer ID Application_ certificate with its private key, exported from
  Keychain Access as a `.p12` file, in base64, and the password it was exported
  with.
- `APPLE_API_KEY_BASE64`, `APPLE_API_KEY_ID` and `APPLE_API_ISSUER`: an App
  Store Connect API key (Users and Access, Integrations, Team Keys, with the
  _Developer_ role), as its `.p8` file in base64, its key ID, and the issuer ID
  shown above the keys. The workflow notarizes with it.
- `MACOS_TEMPORARY_KEYCHAIN_PASSWORD`: any random password, for the keychain the
  workflow creates and deletes.
- `APT_SIGNING_KEY`: the apt repository's [signing key](#signing-key). A release
  fails at its start without it.
- `SPARKLE_PRIVATE_KEY`: the macOS app's
  [update signing key](#update-signing-key). A release fails at its start
  without it.

Set each with `gh secret set <name> --env release`, or from a file with
`base64 -i <file> | gh secret set <name> --env release`. Only the jobs of the
release run in that environment, so a workflow of another branch cannot read
them; but whoever may push a `v*` tag may release.

From the outputs of the infrastructure's deployment, as
[`infrastructure.md`](infrastructure.md#github) says: the secrets
`AWS_RELEASER_ROLE_ARN`, the role the publish job takes through GitHub's OIDC,
which trusts the jobs of the environment `release`, and `DOWNLOADS_BUCKET_NAME`;
and the variables `AWS_REGION` and `SITE_DISTRIBUTION_ID`, the CloudFront
distribution whose `/downloads/*` the job invalidates.

Workflows pin each action to the commit of a release, named in a comment beside
it; update both together.

## GNOME Shell's versions

The `.deb` installs Cyrano's GNOME Shell extension, through which the desktop
app reads the pointer under Wayland on GNOME. Its `metadata.json` lists, in
`shell-version`, the major versions of GNOME Shell that it runs on: GNOME Shell
marks any other out of date and does not load it, and the desktop app then reads
no pointer. GNOME releases a major version every March and September, and Ubuntu
ships it a month later, in its release of April or October. Once that Ubuntu
release is out, add it to `scripts/gnome-shell-tests/ubuntu-releases.sh`, run
`mise run test:gnome-shell`, fix what differs, add the version to
`shell-version`, and release. The tests then run on the GNOME of Ubuntu's latest
release and of its latest LTS release, 26.04, whose GNOME 50 is the oldest on
whose Wayland the desktop app runs. Drop an interim release from the tested list
when the next one replaces it, since each release adds a job of some minutes to
CI, but keep its version in `shell-version`, as every version from 50 up: users
of that release, still supported for months, and of other distributions on that
GNOME, update the `.deb` too, and without their version the extension would be
out of date and their click steps would end with the next button. A version
between the tested ones is then listed untested, which is acceptable: each was
tested while it was the latest, and the extension takes little from GNOME Shell
(its pointer, its monitors' views and the session bus), so a change that breaks
it on an untested version would most likely break it on the newer, tested one
too, where the tests catch it. Under Wayland on a GNOME older than 50, the
extension is out of date and nothing is promised; there, as on Ubuntu 24.04 and
Zorin OS 18, the user chooses the X11 session at the login screen.

GNOME Shell loads an extension's files at the login only: after an update of the
`.deb`, until the user logs in again, the new desktop app talks to the extension
of the old one. A change to the extension's D-Bus interface leaves the desktop
app without a pointer observer until that next login, and its click steps end
with the next button.

## libwebrtc

LiveKit's bindings to libwebrtc, the crate `libwebrtc` of `Cargo.toml`, link a
prebuilt static libwebrtc from a GitHub release of LiveKit's
(`https://github.com/livekit/rust-sdks/releases/download/<tag>/webrtc-<os>-<arch>-release.zip`),
of the tag that the constant `WEBRTC_TAG` of the crate `webrtc-sys-build` names.
Left to itself, the build script of `webrtc-sys` downloads it with no checksum,
and an asset of a release can be replaced under its tag. Nothing that is
released or checked here links that download: the QA, the scripts of the
display, GNOME Shell, `.deb`, macOS app and Windows app tests, and the three
builds of the release set `LK_CUSTOM_WEBRTC` to the directory that
[`scripts/fetch-libwebrtc.sh`](../scripts/fetch-libwebrtc.sh) prints. For a Rust
target, or the host's, the script:

1. fails unless the tag that
   [`scripts/libwebrtc-pin.sh`](../scripts/libwebrtc-pin.sh) pins is the
   `WEBRTC_TAG` of the `webrtc-sys-build` that `Cargo.lock` locks;
2. downloads the target's archive of that tag into `target/libwebrtc/<tag>/`,
   unless the copy there still has the SHA-256 that the pin gives it, and fails,
   keeping nothing, when the download has another;
3. extracts the archive again, at every run, so that a directory restored from a
   cache of CI, which no hash covers, is never used, and prints its path. Only
   the display tests that the QA runs reuse, for the same target, the directory
   that the QA's own run of the script extracted, which the QA names to them in
   `CYRANO_QA_VERIFIED_LIBWEBRTC_DIRECTORY`.

The pin holds the SHA-256 of the archive of every target that something here
builds for: `linux-x64` (CI and the `.deb`), `mac-arm64` and `mac-x64` (the
developer's Mac, GitHub's macOS runners and the universal app), `win-x64` (CI's
Windows runners and the setup program), and `linux-arm64` (the build of the
GNOME Shell tests in a container on a Mac with Apple Silicon). A new target adds
its archive there, and its case to the script.

An upgrade of `libwebrtc` that locks a `webrtc-sys-build` with another
`WEBRTC_TAG` fails the QA with
`fetch-libwebrtc: Cargo.lock locks webrtc-sys-build-<version>, whose bindings are written against libwebrtc <tag>, but scripts/libwebrtc-pin.sh pins <old tag>`.
To pin the new tag:

1. Download its archives into an empty directory:

   ```sh
   tag=<tag>
   for triple in linux-arm64 linux-x64 mac-arm64 mac-x64 win-x64; do
       curl --fail --location --remote-name \
           "https://github.com/livekit/rust-sdks/releases/download/$tag/webrtc-$triple-release.zip"
   done
   shasum -a 256 webrtc-*.zip
   ```

2. Check each SHA-256 against the digest that GitHub keeps of the asset,
   `gh api repos/livekit/rust-sdks/releases/tags/$tag --jq '.assets[] | [.digest, .name] | @tsv'`,
   and stop if any differs.
3. In `scripts/libwebrtc-pin.sh`, set `libwebrtc_tag` to the tag and replace the
   lines of `libwebrtc_archive_sha256s` with those that `shasum` printed.
4. Run `mise run qa`, which fetches the host's archive against the new pin.

A download whose SHA-256 differs from its pin, under the same tag, fails every
build that fetches it: find out why the asset changed before pinning it.

## Sparkle

The macOS app embeds `Sparkle.framework` from a release of Sparkle's on GitHub,
`Sparkle-<version>.tar.xz`, and the release signs the update with that archive's
`bin/sign_update`. [`scripts/fetch-sparkle.sh`](../scripts/fetch-sparkle.sh)
fetches it, as the release and the macOS app tests do, and extracts it only when
it has the SHA-256 that [`scripts/sparkle-pin.sh`](../scripts/sparkle-pin.sh)
pins. The desktop app does not link Sparkle: it loads the framework from its
bundle at start, so that `cargo build` needs no Sparkle, and a development
build, which runs from outside `/Applications`, does not update.

To pin another version, download its archive, check its SHA-256 against the
digest that GitHub keeps of it,
`gh api repos/sparkle-project/Sparkle/releases/tags/<version> --jq '.assets[] | [.digest, .name] | @tsv'`,
and set both in `scripts/sparkle-pin.sh`. Read Sparkle's changelog for changes
to `SPUUserDriver`, the protocol that the desktop app implements to show
nothing.

## Checking the packaging locally

On a Mac, sign ad hoc (`-`) instead of with the Developer ID, and skip
notarizing:

```sh
rustup target add x86_64-apple-darwin
for target in aarch64-apple-darwin x86_64-apple-darwin; do
    libwebrtc_directory=$(scripts/fetch-libwebrtc.sh "$target") || break
    LK_CUSTOM_WEBRTC=$libwebrtc_directory MACOSX_DEPLOYMENT_TARGET=14.0 \
        cargo build --release --locked -p cyrano --target "$target"
done
lipo -create -output target/cyrano target/*-apple-darwin/release/cyrano
sparkle_directory=$(scripts/fetch-sparkle.sh)
packaging/macos/make-app.sh 0.0.0 target/cyrano - "$sparkle_directory" - target/dist
packaging/macos/make-dmg.sh 0.0.0 target/dist/Cyrano.app - target/dist
```

An app signed ad hoc cannot load Sparkle: under the hardened runtime, a
framework must have the app's Team ID, which an ad hoc signature lacks. It runs
without updates.

The `.deb` needs Ubuntu: after `packaging/linux/install-build-dependencies.sh`
and
`libwebrtc_directory=$(scripts/fetch-libwebrtc.sh) && LK_CUSTOM_WEBRTC=$libwebrtc_directory cargo build --release -p cyrano`,
run `packaging/linux/make-deb.sh 0.0.0 target/release/cyrano target/dist`.
Without the repository's public key as its fourth argument, the package sets up
no apt repository.

[`packaging/linux/test-apt-repository.sh`](../packaging/linux/test-apt-repository.sh)
tests the apt repository on Ubuntu with Docker, with a throwaway key and a
stand-in for the desktop app: in a clean Ubuntu 24.04, a package installed by
hand must upgrade to the next through `apt update` and `apt upgrade`. The QA
runs it on every commit.
