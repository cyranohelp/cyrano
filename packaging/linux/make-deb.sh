#!/usr/bin/env bash
# Usage: packaging/linux/make-deb.sh <version> <binary> <output-directory> [<repository-public-key>]
#
# Makes cyrano_<version>_<architecture>.deb in the output directory, for the
# architecture of the machine that runs it, and prints its path. Given the
# public key of Cyrano's apt repository, as export-public-key.sh writes it, the
# package also sets up the repository, which then brings it its updates; a
# release always gives it. Needs dpkg-deb and dpkg-shlibdeps (package
# dpkg-dev).
set -euo pipefail

version=$1
binary=$2
output_directory=$3
repository_public_key=${4:-}

repository=$(cd "$(dirname "$0")/../.." && pwd)
packaging="$repository/packaging/linux"
architecture=$(dpkg --print-architecture)
work_directory=$(mktemp -d)
trap 'rm -rf "$work_directory"' EXIT
package_root="$work_directory/root"

install -D -m 755 "$binary" "$package_root/usr/bin/cyrano"
install -D -m 644 "$repository/assets/linux/cyrano.desktop" "$package_root/usr/share/applications/cyrano.desktop"
install -D -m 644 "$repository/assets/linux/cyrano-settings.desktop" \
    "$package_root/usr/share/applications/cyrano-settings.desktop"
# The desktop app starts at every login, for every user.
install -D -m 644 "$repository/assets/linux/cyrano.desktop" "$package_root/etc/xdg/autostart/cyrano.desktop"
for size in 16 24 32 48 64 128 256 512; do
    install -D -m 644 "$repository/assets/icons/cyrano-icon-$size.png" \
        "$package_root/usr/share/icons/hicolor/${size}x${size}/apps/cyrano.png"
done
install -D -m 644 "$repository/assets/cyrano-icon.svg" "$package_root/usr/share/icons/hicolor/scalable/apps/cyrano.svg"
# The tray icon, which the notification area finds by its name in the theme:
# a symbolic icon, which it draws in the colour of its panel's text.
install -D -m 644 "$repository/assets/cyrano-tray-symbolic.svg" \
    "$package_root/usr/share/icons/hicolor/symbolic/apps/cyrano-tray-symbolic.svg"
# Under Wayland, on GNOME, the desktop app reads the pointer from its GNOME
# Shell extension, which GNOME Shell finds at the next login, and which the
# desktop app then enables for its user.
"$packaging/install-gnome-shell-extension.sh" "$package_root" > /dev/null
if [[ -n "$repository_public_key" ]]; then
    install -D -m 644 "$repository_public_key" "$package_root/usr/share/keyrings/cyrano-archive-keyring.gpg"
    # Not a conffile, unlike the autostart entry: removing the package removes
    # it with the key it names, which would otherwise break `apt update`, and
    # installing the package by hand enables the repository again after
    # Ubuntu's release upgrade disabled it.
    install -D -m 644 "$packaging/cyrano.sources" "$package_root/etc/apt/sources.list.d/cyrano.sources"
fi

# dpkg-shlibdeps reads the libraries the binary links against, and looks for a
# debian/control in the directory it runs in.
mkdir "$work_directory/debian"
touch "$work_directory/debian/control"
linked_depends=$(cd "$work_directory" && dpkg-shlibdeps -O "$package_root/usr/bin/cyrano" | sed -n 's/^shlibs:Depends=//p')
# The libraries winit, glutin and wgpu load at run time on X11, which
# dpkg-shlibdeps cannot see, and PulseAudio's client, which libwebrtc loads for
# a remote support session's voices, falling back on ALSA without it.
loaded_depends="libx11-6, libx11-xcb1, libxcursor1, libxi6, libxrandr2, libxkbcommon-x11-0, libgl1, libpulse0"
# Under Wayland the screen capturer casts the screen through the desktop portal
# and PipeWire, whose client library the binary links, and so dpkg-shlibdeps
# lists, and the user interface binds the shortcuts through the desktop
# portal's global shortcuts portal. Their services, xdg-desktop-portal-gnome,
# GNOME Settings' provider of the global shortcuts, PipeWire and WirePlumber,
# are not declared: Ubuntu's GNOME session brings them, and an X11 desktop,
# such as XFCE, needs none of them.

installed_size=$(du -sk "$package_root" | cut -f1)
mkdir "$package_root/DEBIAN"
# The control file's description is in English only: a package carries one, and
# apt shows a translation only from a repository's i18n/Translation-<language>.
sed -e "s/@VERSION@/$version/" \
    -e "s/@ARCHITECTURE@/$architecture/" \
    -e "s/@INSTALLED_SIZE@/$installed_size/" \
    -e "s/@DEPENDS@/$linked_depends, $loaded_depends/" \
    "$packaging/control" > "$package_root/DEBIAN/control"
# Files under /etc are the administrator's: an upgrade keeps their changes.
echo /etc/xdg/autostart/cyrano.desktop > "$package_root/DEBIAN/conffiles"

mkdir -p "$output_directory"
deb_path="$output_directory/cyrano_${version}_${architecture}.deb"
dpkg-deb --build --root-owner-group "$package_root" "$deb_path" > /dev/null
echo "$deb_path"
