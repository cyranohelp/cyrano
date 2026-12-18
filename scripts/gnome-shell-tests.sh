#!/usr/bin/env bash
# The tests that need GNOME Shell on Wayland: those in the tests/on_gnome_shell.rs
# of the packages that scripts/gnome-shell-tests/packages.sh lists, which
# `#[ignore]` marks, as it marks every test that needs a display.
# `scripts/qa.sh` runs them on Linux; `mise run test:gnome-shell` runs them
# alone, on macOS too.
#
# For each version of GNOME below, a container of the Ubuntu that ships it runs
# a headless GNOME Shell on Wayland (scripts/gnome-shell-tests/), with XWayland,
# Cyrano's GNOME Shell extension and .desktop file installed as the .deb
# installs them, PipeWire and GNOME's desktop portal, and a native Wayland
# window; the tests run in its desktop session, one at a time,
# since they move its pointer, and each in a process of its own, since winit
# makes one event loop per process and a test's windows end with its process.
# Then GNOME Shell starts again, as at a new login, with the extension enabled,
# and one test connects while GNOME Shell loads it. With Docker where its
# daemon runs, else with Podman. On Linux the tests are built here, with what
# packaging/linux/install-build-dependencies.sh installs; elsewhere, in a
# container of Ubuntu 24.04 with what it installs and the Rust toolchain that
# rust-toolchain.toml pins (scripts/gnome-shell-tests/Builder.Containerfile).
#
# A package adds its tests by listing itself in
# scripts/gnome-shell-tests/packages.sh; they share the crate
# cyrano-gnome-shell-testing, and find in their environment the desktop
# session's, XWayland's display, and the native Wayland window's title and the
# file of its clicks.
set -euo pipefail
cd "$(dirname "$0")/.."

source scripts/gnome-shell-tests/packages.sh
# The Ubuntu releases whose GNOME the tests run on: 26.10 has GNOME 51, the
# latest; 26.04 GNOME 50, the oldest on whose Wayland Cyrano runs. Each adds
# some minutes to CI's QA.
ubuntu_releases=(26.10 26.04)
# How long GNOME Shell may take to start, rendering in software.
start_limit_seconds=180
# The test that runs alone right after GNOME Shell starts again, with Cyrano's
# extension enabled and, before it, slow-extension/, which takes seconds to load:
# what the desktop app meets when it starts with the desktop session.
starting_test=connecting_while_gnome_shell_loads_its_extensions_waits_for_cyranos
slow_extension_sources=scripts/gnome-shell-tests/slow-extension
slow_extension_uuid=$(sed -n 's/^ *"uuid": "\(.*\)",$/\1/p' "$slow_extension_sources/metadata.json")

# Docker where its daemon runs, as on CI's runner, which has Podman too; else
# Podman, as on the developer's Mac.
if command -v docker > /dev/null && docker info > /dev/null 2>&1; then
    engine=docker
elif command -v podman > /dev/null; then
    engine=podman
else
    echo "GNOME Shell tests: Docker or Podman is missing: install one of them" >&2
    exit 1
fi

# In TMPDIR, which macOS's mktemp ignores without a template.
work_directory=$(mktemp -d "${TMPDIR:-/tmp}/cyrano-gnome-shell-tests.XXXXXX")
containers=()
cleanup() {
    if [[ ${#containers[@]} -gt 0 ]]; then
        "$engine" rm --force "${containers[@]}" > /dev/null 2>&1 || true
    fi
    rm -rf "$work_directory"
}
trap cleanup EXIT

package_arguments=()
for package in "${gnome_shell_test_packages[@]}"; do
    package_arguments+=(--package "$package")
done

# The test binaries, which cargo lists in its messages, into
# $work_directory/tests, where every container finds them.
echo "== building the tests that need GNOME Shell"
mkdir "$work_directory/tests"
if [[ "$(uname -s)" == Linux ]]; then
    # The prebuilt libwebrtc of scripts/libwebrtc-pin.sh, verified.
    LK_CUSTOM_WEBRTC=$(scripts/fetch-libwebrtc.sh)
    export LK_CUSTOM_WEBRTC
    cargo test --locked "${package_arguments[@]}" --test on_gnome_shell --no-run --message-format=json-render-diagnostics \
        > "$work_directory/cargo-messages.json"
    repository_in_build=$PWD
else
    toolchain=$(sed -n 's/^channel = "\(.*\)"$/\1/p' rust-toolchain.toml)
    # libwebrtc's build needs the clang that install-build-dependencies.sh
    # installs, which it names to CI's jobs only.
    clang_version=$(sed -n 's/^clang_version=//p' packaging/linux/install-build-dependencies.sh)
    # In an image of the build dependencies, built once and kept while they
    # and the toolchain stay the same. The registry stays in a volume between
    # runs, and the build in target/gnome-shell-tests.
    builder_image=localhost/cyrano-gnome-shell-tests-builder:$toolchain
    echo "== building the image of the build"
    "$engine" build --quiet --tag "$builder_image" --build-arg "TOOLCHAIN=$toolchain" \
        --file scripts/gnome-shell-tests/Builder.Containerfile packaging/linux > /dev/null
    # The prebuilt libwebrtc of scripts/libwebrtc-pin.sh for the container's
    # target, its architecture on this machine, verified here, in the
    # repository that the container mounts. A path outside it would name no
    # directory in the container, where webrtc-sys's build script would then
    # download one, unverified.
    container_target=$("$engine" run --rm "$builder_image" rustc -vV | sed -n 's/^host: //p')
    libwebrtc_directory=$(scripts/fetch-libwebrtc.sh "$container_target")
    if [[ "$libwebrtc_directory" != "$PWD"/* ]]; then
        echo "GNOME Shell tests: libwebrtc is outside the repository, at $libwebrtc_directory" >&2
        exit 1
    fi
    "$engine" run --rm --volume "$PWD:/repository" --workdir /repository \
        --volume cyrano-gnome-shell-tests-cargo-registry:/usr/local/cargo/registry \
        --env RUSTUP_TOOLCHAIN="$toolchain" --env CARGO_TARGET_DIR=/repository/target/gnome-shell-tests \
        --env CXX="clang++-$clang_version" --env LK_CUSTOM_WEBRTC="/repository${libwebrtc_directory#"$PWD"}" \
        "$builder_image" \
        cargo test --locked "${package_arguments[@]}" --test on_gnome_shell --no-run --message-format=json-render-diagnostics \
        > "$work_directory/cargo-messages.json"
    repository_in_build=/repository
fi
sed -n 's/.*"profile":{[^}]*"test":true}.*"executable":"\([^"]*\)".*/\1/p' "$work_directory/cargo-messages.json" |
    while read -r executable; do
        cp "$PWD${executable#"$repository_in_build"}" "$work_directory/tests/"
    done

extension_directory=$(packaging/linux/install-gnome-shell-extension.sh "$work_directory/root")
# The slow extension runs on the versions of GNOME Shell that Cyrano's lists,
# which its metadata.json takes from Cyrano's here, so that one list says
# them: on another, GNOME Shell would not load it.
slow_extension_directory=$work_directory/slow-extension
mkdir "$slow_extension_directory"
cp "$slow_extension_sources/extension.js" "$slow_extension_directory/"
shell_version_line=$(grep '"shell-version"' "$extension_directory/metadata.json")
awk -v shell_version_line="${shell_version_line%,}," '{ print } /"uuid"/ { print shell_version_line }' \
    "$slow_extension_sources/metadata.json" > "$slow_extension_directory/metadata.json"

# Runs a command in the desktop session of `container`, as its user.
in_desktop_session() {
    local container=$1
    shift
    "$engine" exec --user tester "$container" bash -c '. /tmp/desktop-session-environment && exec "$@"' bash "$@"
}

# Evaluates JavaScript in the GNOME Shell of `container`, in unsafe mode.
shell_eval() {
    in_desktop_session "$1" gdbus call --session --dest org.gnome.Shell --object-path /org/gnome/Shell \
        --method org.gnome.Shell.Eval "$2"
}

failures=0
# Runs, in the desktop session of `container`, each test of every test binary
# that the arguments given choose among the ignored ones, each in a process of
# its own.
run_tests() {
    local container=$1
    shift
    local test_binary test_names test_name
    for test_binary in "$work_directory"/tests/*; do
        test_binary=/gnome-shell-tests/$(basename "$test_binary")
        test_names=$(in_desktop_session "$container" "$test_binary" --ignored --list --format=terse "$@" |
            sed -n 's/: test$//p')
        for test_name in $test_names; do
            if ! in_desktop_session "$container" "$test_binary" --ignored --exact "$test_name"; then
                failures=$((failures + 1))
                echo "== GNOME Shell's log"
                "$engine" exec "$container" tail -n 50 /tmp/gnome-shell.log || true
            fi
        done
    done
}

for ubuntu_release in "${ubuntu_releases[@]}"; do
    image=localhost/cyrano-gnome-shell-tests:$ubuntu_release
    container=cyrano-gnome-shell-tests-$ubuntu_release
    echo "== GNOME Shell of Ubuntu $ubuntu_release: building its image"
    "$engine" build --quiet --tag "$image" --build-arg "BASE=docker.io/library/ubuntu:$ubuntu_release" \
        --file scripts/gnome-shell-tests/Containerfile scripts/gnome-shell-tests > /dev/null
    "$engine" rm --force "$container" > /dev/null 2>&1 || true
    containers+=("$container")
    "$engine" run --detach --name "$container" \
        --volume "$extension_directory:/usr/share/gnome-shell/extensions/$(basename "$extension_directory"):ro" \
        --volume "$slow_extension_directory:/usr/share/gnome-shell/extensions/$slow_extension_uuid:ro" \
        --volume "$PWD/assets/linux/cyrano.desktop:/usr/share/applications/cyrano.desktop:ro" \
        --volume "$work_directory/tests:/gnome-shell-tests:ro" "$image" > /dev/null
    echo "== GNOME Shell of Ubuntu $ubuntu_release: starting"
    started_at=$SECONDS
    # GNOME Shell is ready once it has loaded its extensions, and knows Cyrano's.
    until in_desktop_session "$container" gdbus call --session --dest org.gnome.Shell --object-path /org/gnome/Shell \
        --method org.gnome.Shell.Extensions.GetExtensionInfo "$(basename "$extension_directory")" 2> /dev/null |
        grep -q "'state'"; do
        if ((SECONDS - started_at > start_limit_seconds)); then
            echo "GNOME Shell tests: GNOME Shell of Ubuntu $ubuntu_release did not start, or did not find the extension:" >&2
            "$engine" exec "$container" cat /tmp/gnome-shell.log >&2 || true
            exit 1
        fi
        sleep 1
    done
    in_desktop_session "$container" gnome-shell --version
    # XWayland's display, which GNOME Shell gives the applications that it
    # starts, for the tests of X11 windows.
    for variable in DISPLAY XAUTHORITY; do
        value=$(shell_eval "$container" "imports.gi.GLib.getenv('$variable')" | sed -n "s/^(true, '\"\(.*\)\"')$/\1/p")
        echo "export $variable=$value"
    done | "$engine" exec --interactive --user tester "$container" tee -a /tmp/desktop-session-environment > /dev/null
    # GNOME's X settings, which a desktop session starts with XWayland: X11
    # windows take their scale from its Xft.dpi.
    "$engine" exec --detach --user tester "$container" bash -c \
        '. /tmp/desktop-session-environment && exec /usr/libexec/gsd-xsettings > /tmp/gsd-xsettings.log 2>&1' > /dev/null
    # The window the tests point at, above the overview that GNOME Shell shows
    # at the login.
    "$engine" exec --detach --user tester "$container" bash -c \
        '. /tmp/desktop-session-environment && exec native-wayland-window.py > /tmp/window.log 2>&1' > /dev/null
    window_title=$(in_desktop_session "$container" printenv NATIVE_WAYLAND_WINDOW_TITLE)
    until shell_eval "$container" "global.get_window_actors().some(actor =>
            actor.meta_window.get_title() === '$window_title' && actor.meta_window.get_client_type() === 0)" |
        grep -q "'true'"; do
        if ((SECONDS - started_at > start_limit_seconds)); then
            echo "GNOME Shell tests: the native Wayland window did not open:" >&2
            "$engine" exec "$container" cat /tmp/window.log >&2 || true
            exit 1
        fi
        sleep 0.5
    done
    shell_eval "$container" "Main.overview.hide()" > /dev/null
    # The virtual pointer that the tests share, which cyrano-gnome-shell-testing
    # keeps as globalThis.cyranoTestPointer: a new one's first clicks reach no
    # application, so it clicks the middle of the native Wayland window until
    # one arrives.
    until [[ $(in_desktop_session "$container" bash -c 'cat "$NATIVE_WAYLAND_WINDOW_CLICKS" 2> /dev/null' | wc -l) -gt 0 ]]; do
        if ((SECONDS - started_at > start_limit_seconds)); then
            echo "GNOME Shell tests: no click of the virtual pointer reached the native Wayland window" >&2
            exit 1
        fi
        shell_eval "$container" "const Clutter = imports.gi.Clutter; const GLib = imports.gi.GLib;
            globalThis.cyranoTestPointer ??= global.stage.get_context().get_backend().get_default_seat()
                .create_virtual_device(Clutter.InputDeviceType.POINTER_DEVICE);
            const pointer = globalThis.cyranoTestPointer;
            const monitor = global.display.get_monitor_geometry(global.display.get_primary_monitor());
            const [x, y] = [monitor.x + monitor.width / 2, monitor.y + monitor.height / 2];
            pointer.notify_absolute_motion(GLib.get_monotonic_time(), x, y);
            pointer.notify_absolute_motion(GLib.get_monotonic_time(), x, y);
            pointer.notify_button(GLib.get_monotonic_time(), 1, Clutter.ButtonState.PRESSED);
            pointer.notify_button(GLib.get_monotonic_time(), 1, Clutter.ButtonState.RELEASED);" > /dev/null
        sleep 0.5
    done
    # The virtual keyboard that the tests share, which cyrano-gnome-shell-testing
    # keeps as globalThis.cyranoTestKeyboard: as a new pointer's first clicks,
    # a new keyboard's first keys may reach no application, so it presses
    # Shift in the native Wayland window, which has the focus, until one
    # arrives.
    until [[ $(in_desktop_session "$container" bash -c 'cat "$NATIVE_WAYLAND_WINDOW_KEYS" 2> /dev/null' | wc -l) -gt 0 ]]; do
        if ((SECONDS - started_at > start_limit_seconds)); then
            echo "GNOME Shell tests: no key of the virtual keyboard reached the native Wayland window" >&2
            exit 1
        fi
        shell_eval "$container" "const Clutter = imports.gi.Clutter; const GLib = imports.gi.GLib;
            globalThis.cyranoTestKeyboard ??= global.stage.get_context().get_backend().get_default_seat()
                .create_virtual_device(Clutter.InputDeviceType.KEYBOARD_DEVICE);
            const keyboard = globalThis.cyranoTestKeyboard;
            keyboard.notify_keyval(GLib.get_monotonic_time(), 0xffe1, Clutter.KeyState.PRESSED);
            keyboard.notify_keyval(GLib.get_monotonic_time(), 0xffe1, Clutter.KeyState.RELEASED);" > /dev/null
        sleep 0.5
    done
    echo "== GNOME Shell of Ubuntu $ubuntu_release: ready in $((SECONDS - started_at)) s, testing"
    run_tests "$container" --skip "$starting_test"
    echo "== GNOME Shell of Ubuntu $ubuntu_release: a new login, with Cyrano's extension enabled, after a slow one"
    in_desktop_session "$container" gsettings set org.gnome.shell enabled-extensions \
        "['$slow_extension_uuid', '$(basename "$extension_directory")']"
    "$engine" restart -t 1 "$container" > /dev/null
    started_at=$SECONDS
    # The test starts as soon as the session bus answers, before GNOME Shell.
    until in_desktop_session "$container" gdbus call --session --dest org.freedesktop.DBus \
        --object-path /org/freedesktop/DBus --method org.freedesktop.DBus.GetId > /dev/null 2>&1; do
        if ((SECONDS - started_at > start_limit_seconds)); then
            echo "GNOME Shell tests: the session bus of Ubuntu $ubuntu_release did not start again" >&2
            exit 1
        fi
        sleep 0.1
    done
    run_tests "$container" --exact "$starting_test"
    "$engine" rm --force "$container" > /dev/null
    # CI's runner keeps nothing from one job to the next, and the rest of the
    # QA needs its disk: elsewhere the image stays, for the next run.
    if [[ -n "${CI:-}" ]]; then
        "$engine" rmi "$image" > /dev/null
        if [[ $engine == docker ]]; then
            docker builder prune --force > /dev/null
        fi
    fi
done

if [[ $failures -gt 0 ]]; then
    echo "GNOME Shell tests: $failures tests failed" >&2
    exit 1
fi
