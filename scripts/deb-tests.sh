#!/usr/bin/env bash
# The install test and the smoke test of the desktop app's .deb, on Ubuntu 24.04
# with Docker, Xvfb and xdotool. `mise run test:deb` runs it.
#
# 1. Builds the desktop app, with the feature development-server-urls, and the
#    fake server, and makes the .deb.
# 2. The install test: installs the .deb, with only the dependencies that it
#    declares, in a clean Ubuntu 24.04 container, checks that it holds Cyrano's
#    GNOME Shell extension, and starts the desktop app there: its overlay must
#    open.
# 3. The smoke test: drives that desktop app through one AI support session against the fake
#    server, with a synthetic press of the shortcut and a synthetic click, and
#    reads what it did from the states that it logs.
#
# The container holds the package and what it depends on, nothing else: the
# X server, xdotool and the fake server run outside it, which shares their
# network and X socket. The desktop app records with the scripted microphone, since
# there is none, and streams its audio to the fake server, which plays
# OpenAI's Realtime API on a plain ws:// URL; its voice gets the text read
# there, as a moment of silence, and finds nothing to play it on, and nor do
# its sound effects, which it then does not wait for.
#
# The package is not the release's: its desktop app is built with the feature
# development-server-urls, which no release has, so that it reads
# CYRANO_API_BASE_URL and CYRANO_AUTH_BASE_URL, which point it at the fake
# server, CYRANO_SCRIPTED_MICROPHONE, which gives it the scripted microphone,
# and CYRANO_LOG_STATES, which makes it log its states whole. Its binary
# differs from the release's in that alone.
set -euo pipefail
cd "$(dirname "$0")/.."

display=:99
fake_server_address=127.0.0.1:8787
# The middle of the screen: the fake server's click step points there.
screen_width=1280
screen_height=800
container=cyrano-deb-tests
tests_name="deb tests"
work_directory=$(mktemp -d)
desktop_app_log=$work_directory/desktop-app.log
desktop_app_exit_status=$work_directory/desktop-app-exit-status
fake_server_log=$work_directory/fake-server.log
background_pids=()

cleanup() {
    local status=$?
    docker rm --force "$container" > /dev/null 2>&1 || true
    if [[ ${#background_pids[@]} -gt 0 ]]; then
        kill "${background_pids[@]}" 2> /dev/null || true
    fi
    echo "== the fake server's log"
    cat "$fake_server_log" 2> /dev/null || true
    if [[ $status -ne 0 ]]; then
        echo "== the desktop app's log"
        cat "$desktop_app_log" 2> /dev/null || true
    fi
    # The container's root wrote the desktop app's files: the host may not delete
    # them all.
    rm -rf "$work_directory" 2> /dev/null || true
}
trap cleanup EXIT

source scripts/smoke-test-ai-support-session.sh

desktop_app_exit() {
    [[ -e "$desktop_app_exit_status" ]] && echo "with status $(cat "$desktop_app_exit_status")"
}

press_shortcut() {
    xdotool keydown F12
}

release_shortcut() {
    xdotool keyup F12
}

click_middle_of_screen() {
    xdotool mousemove $((screen_width / 2)) $((screen_height / 2)) mousedown 1
    sleep 0.3
    xdotool mouseup 1
}

echo "== building the desktop app and the fake server"
# Against the prebuilt libwebrtc of scripts/libwebrtc-pin.sh, verified, as the
# release builds.
LK_CUSTOM_WEBRTC=$(scripts/fetch-libwebrtc.sh)
export LK_CUSTOM_WEBRTC
# The feature reads the fake server's URLs from the environment. Only a test
# passes it: push-tag.yml builds the release without it.
cargo build --release --locked -p cyrano --features development-server-urls
cargo build --release --locked -p cyrano-fake-server
# The package is never released: its version does not matter.
deb_path=$(packaging/linux/make-deb.sh 0.0.0 target/release/cyrano "$work_directory")
# The sizes of the binary and of the package, to follow in CI's log.
ls -l target/release/cyrano "$deb_path"

echo "== starting the X server and the fake server"
# Without -noreset, Xvfb resets whenever its last client disconnects, as
# xdotool does, and refuses connections meanwhile.
Xvfb "$display" -screen 0 "${screen_width}x${screen_height}x24" -nolisten tcp -ac -noreset &
background_pids+=($!)
target/release/cyrano-fake-server "$fake_server_address" > "$fake_server_log" 2>&1 &
background_pids+=($!)
export DISPLAY=$display
wait_until 10 "the X server's start" xdotool getmouselocation
wait_until 10 "the fake server's start" grep -q "listening" "$fake_server_log"

echo "== install test: installing the package in a clean Ubuntu 24.04 container"
docker run --detach --name "$container" --network host --ipc host \
    --volume /tmp/.X11-unix:/tmp/.X11-unix --volume "$work_directory:/deb-tests" \
    ubuntu:24.04 sleep infinity > /dev/null
docker exec --env DEBIAN_FRONTEND=noninteractive "$container" bash -c \
    "apt-get update -qq && apt-get install --yes --no-install-recommends -qq '/deb-tests/$(basename "$deb_path")' > /dev/null"
if docker exec "$container" ldd /usr/bin/cyrano | grep "not found"; then
    fail "the package does not depend on every library that the desktop app links against"
fi
# Cyrano's GNOME Shell extension, as GNOME Shell finds it at the next login.
for extension_file in extension.js metadata.json; do
    if ! docker exec "$container" test -f "/usr/share/gnome-shell/extensions/cyrano@cyrano.help/$extension_file"; then
        fail "the package does not install the GNOME Shell extension's $extension_file"
    fi
done
# The tray icon, which the notification area finds by its name in the theme.
if ! docker exec "$container" test -f /usr/share/icons/hicolor/symbolic/apps/cyrano-tray-symbolic.svg; then
    fail "the package does not install the tray icon"
fi

echo "== install test: starting the desktop app"
# A stored account, whose refresh token the fake server's token endpoint takes.
mkdir -p "$work_directory/home/.config/cyrano"
echo '{"email":"smoke-test@example.com","refresh_token":"fake-refresh-token"}' \
    > "$work_directory/home/.config/cyrano/account.json"
# Cyrano as the AI provider, so that the desktop app runs against the fake
# server. It is not offered until its service opens: the configuration may
# choose it only in a build with the feature development-server-urls, with
# CYRANO_API_BASE_URL set, as it is here.
printf 'language = "en"\nai_provider = "cyrano"\n' > "$work_directory/home/.config/cyrano/config.toml"
docker exec --detach \
    --env DISPLAY="$display" \
    --env HOME=/deb-tests/home \
    --env CYRANO_API_BASE_URL="http://$fake_server_address" \
    --env CYRANO_AUTH_BASE_URL="http://$fake_server_address" \
    --env CYRANO_SCRIPTED_MICROPHONE=1 \
    --env CYRANO_LOG_STATES=1 \
    "$container" bash -c "cyrano 2> /deb-tests/desktop-app.log; echo \$? > /deb-tests/$(basename "$desktop_app_exit_status")"
wait_until 60 "the opening of the overlay" xdotool search --name '^Cyrano \(guide\)$'
wait_until 10 "the AI support session's first state" logged_phase Idle
echo "install test: passed"

run_smoke_ai_support_session
