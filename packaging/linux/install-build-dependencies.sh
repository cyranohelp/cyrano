#!/usr/bin/env bash
# Installs, on Ubuntu 24.04, the system libraries the workspace links against
# and the headers and compilers its build scripts need. The libraries the
# desktop app loads only at run time (X11, xkbcommon, EGL, Vulkan) need no headers.
#
# libwebrtc's bindings compile against the libc++ inside the prebuilt
# libwebrtc, which needs clang 21, while Ubuntu 24.04 has clang 18: the script
# installs clang 21 from LLVM's apt repository, and in GitHub Actions points
# CXX at it for the job's later steps. Elsewhere, export CXX=clang++-21 before
# building.
set -euo pipefail

clang_version=21
packages=(
    pkg-config
    # cpal's ALSA backend.
    libasound2-dev
    # PipeWire's client library, which carries the screen casts of the screen
    # capturer under Wayland, and xcap's, through bindings that bindgen
    # generates, which needs libclang; for xcap, EGL and GBM for wlroots
    # screenshots, and xcb with RandR for X11.
    libpipewire-0.3-dev
    libclang-dev
    libegl-dev
    libgbm-dev
    libxcb1-dev
    libxcb-randr0-dev
    # libwebrtc's bindings: the C++ compiler they need, and GLib and GIO,
    # whose headers their build script looks up with pkg-config, and which
    # cyrano-libwebrtc-helper-call-receiver links.
    "clang-$clang_version"
    libglib2.0-dev
    # scripts/fetch-libwebrtc.sh extracts the prebuilt libwebrtc with it.
    unzip
    # rfd's file dialog, with which the settings window picks a
    # helper's photo: GTK 3, which the desktop app links against, so dpkg-shlibdeps
    # lists it among the .deb's dependencies.
    libgtk-3-dev
)

# Through sudo, unless it runs as root, as in the image in which
# scripts/gnome-shell-tests.sh builds its tests outside Linux.
as_root() {
    if [[ $(id -u) -eq 0 ]]; then
        "$@"
    else
        sudo "$@"
    fi
}

# LLVM's own repository of clang for Ubuntu 24.04 (noble).
curl --fail --silent --show-error --location https://apt.llvm.org/llvm-snapshot.gpg.key |
    as_root tee /etc/apt/trusted.gpg.d/apt.llvm.org.asc > /dev/null
echo "deb http://apt.llvm.org/noble/ llvm-toolchain-noble-$clang_version main" |
    as_root tee "/etc/apt/sources.list.d/llvm-toolchain-noble-$clang_version.list" > /dev/null

as_root apt-get update
as_root apt-get install --yes --no-install-recommends "${packages[@]}"

if [[ -n "${GITHUB_ENV:-}" ]]; then
    echo "CXX=clang++-$clang_version" >> "$GITHUB_ENV"
fi
