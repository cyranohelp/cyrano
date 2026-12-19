#!/usr/bin/env bash
# The install test and the smoke test of the desktop app on macOS, for
# GitHub's macOS runners only. `mise run test:macos-app` runs it.
#
# 1. Builds the desktop app, with the feature development-server-urls, and the
#    fake server, and makes the app and its disk image, signed ad hoc.
# 2. The install test: copies the app from the disk image to /Applications, as
#    the user drags it, grants it the Screen Recording permission, and opens
#    it: it must reach its first state and open its overlay.
# 3. The smoke test: drives the app through one AI support session against the fake
#    server, with posted key and mouse events, and reads what it did from the
#    states that it logs.
#
# The user grants Screen Recording in a prompt at the first capture. Here the
# script writes the grant into the system's permissions database, which only
# a Mac with System Integrity Protection off allows, as GitHub's runners have
# it, and silences the reminder that macOS shows anyway, which would cover the
# middle of the screen, where the test clicks. The app records with the
# scripted microphone, so it needs no other permission; osascript, which posts
# the events, has the runner's.
#
# The app is not the release's: its desktop app is built with the feature
# development-server-urls, which no release has, so that it reads
# CYRANO_API_BASE_URL and CYRANO_AUTH_BASE_URL, which point it at the fake
# server, CYRANO_SCRIPTED_MICROPHONE, which gives it the scripted microphone,
# and CYRANO_LOG_STATES, which makes it log its states whole. Its binary
# differs from the release's in that, and in how _qa.yml builds it: for the
# runner's architecture only, with no deployment target.
set -euo pipefail
cd "$(dirname "$0")/.."

tests_name="macOS app tests"
fake_server_address=127.0.0.1:8787
bundle_identifier=help.cyrano.Cyrano
app=/Applications/Cyrano.app
work_directory=$(mktemp -d)
desktop_app_home=$work_directory/home
desktop_app_log=$work_directory/desktop-app.log
fake_server_log=$work_directory/fake-server.log
# Where the workflow takes the screen from, when a test fails.
failure_screenshot=target/macos-app-tests-failure.png
desktop_app_pid=
background_pids=()

if [[ -z "${CI:-}" ]]; then
    echo "$tests_name: only in CI: they write the system's permissions database, install the app in" \
        "/Applications and move the pointer" >&2
    exit 1
fi

cleanup() {
    local status=$?
    if [[ $status -ne 0 ]]; then
        screencapture -x "$failure_screenshot" || true
    fi
    if [[ -n "$desktop_app_pid" ]]; then
        kill "$desktop_app_pid" 2> /dev/null || true
    fi
    if [[ ${#background_pids[@]} -gt 0 ]]; then
        kill "${background_pids[@]}" 2> /dev/null || true
    fi
    echo "== the fake server's log"
    cat "$fake_server_log" 2> /dev/null || true
    if [[ $status -ne 0 ]]; then
        # Its own log, cyrano.log, holds the same lines as its standard error,
        # each after the time it was written at, which shows when what
        # happened against the steps of this script. The standard error
        # instead, should the app have stopped before starting its log. A
        # desktop app that started again, as after a panic of the AI support
        # session's thread, kept the log of the one before, with the panic,
        # as cyrano.previous.log: it comes first.
        local configuration_directory="$desktop_app_home/.config/cyrano"
        if [[ -f "$configuration_directory/cyrano.previous.log" ]]; then
            echo "== the log of the desktop app that ran before"
            cat "$configuration_directory/cyrano.previous.log"
        fi
        echo "== the desktop app's log"
        cat "$configuration_directory/cyrano.log" 2> /dev/null || cat "$desktop_app_log" 2> /dev/null || true
    fi
    rm -rf "$work_directory"
}
trap cleanup EXIT

source scripts/smoke-test-ai-support-session.sh

desktop_app_exit() {
    [[ -n "$desktop_app_pid" ]] && ! kill -0 "$desktop_app_pid" 2> /dev/null && echo "its log below"
}

# Posts the CoreGraphics event that the JavaScript expression $1 makes, where
# the events of the keyboard and the mouse enter.
post_event() {
    osascript -l JavaScript -e "ObjC.import('Cocoa'); \$.CGEventPost(\$.kCGHIDEventTap, $1)"
}

# 111 is F12's key code, kVK_F12.
press_shortcut() {
    post_event '$.CGEventCreateKeyboardEvent(null, 111, true)'
}

release_shortcut() {
    post_event '$.CGEventCreateKeyboardEvent(null, 111, false)'
}

click_middle_of_screen() {
    local middle='$.CGPointMake($.NSScreen.mainScreen.frame.size.width / 2, $.NSScreen.mainScreen.frame.size.height / 2)'
    post_event "\$.CGEventCreateMouseEvent(null, \$.kCGEventMouseMoved, $middle, \$.kCGMouseButtonLeft)"
    post_event "\$.CGEventCreateMouseEvent(null, \$.kCGEventLeftMouseDown, $middle, \$.kCGMouseButtonLeft)"
    sleep 0.3
    post_event "\$.CGEventCreateMouseEvent(null, \$.kCGEventLeftMouseUp, $middle, \$.kCGMouseButtonLeft)"
}

# Whether the desktop app has a window named $1 on the screen.
desktop_app_window() {
    local window_name=$1
    osascript -l JavaScript -e "ObjC.import('Cocoa');
        ObjC.deepUnwrap(ObjC.castRefToObject(\$.CGWindowListCopyWindowInfo(\$.kCGWindowListOptionOnScreenOnly, 0)))
            .some(function (window) { return window.kCGWindowOwnerPID == $desktop_app_pid && window.kCGWindowName == '$window_name'; })" |
        grep -q true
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
sparkle_directory=$(scripts/fetch-sparkle.sh)
# The app is never released: its version does not matter. Signed ad hoc, it
# cannot load Sparkle, and needs no public key.
packaging/macos/make-app.sh 0.0.0 target/release/cyrano - "$sparkle_directory" - "$work_directory"
dmg_path=$(packaging/macos/make-dmg.sh 0.0.0 "$work_directory/Cyrano.app" - "$work_directory")
# The sizes of the binary and of the disk image, to follow in CI's log.
ls -l target/release/cyrano "$dmg_path"

echo "== starting the fake server"
target/release/cyrano-fake-server "$fake_server_address" > "$fake_server_log" 2>&1 &
background_pids+=($!)
wait_until 10 "the fake server's start" grep -q "listening" "$fake_server_log"

echo "== install test: copying the app from the disk image to /Applications"
mount_point=$(hdiutil attach -nobrowse -readonly "$dmg_path" | awk -F '\t' '/\/Volumes\// { print $NF }')
rm -rf "$app"
ditto "$mount_point/Cyrano.app" "$app"
hdiutil detach "$mount_point" > /dev/null
codesign --verify --deep --strict "$app"

echo "== install test: granting the app Screen Recording"
# The grant holds for the app's code signature, here an ad hoc one: its
# designated requirement, compiled.
codesign --display -r- "$app" 2>&1 | sed -n -E 's/^(# )?designated => //p' > "$work_directory/requirement.txt"
csreq -r "$work_directory/requirement.txt" -b "$work_directory/requirement.bin"
requirement_hex=$(xxd -p "$work_directory/requirement.bin" | tr -d '\n')
sudo sqlite3 "/Library/Application Support/com.apple.TCC/TCC.db" \
    "INSERT OR REPLACE INTO access (service, client, client_type, auth_value, auth_reason, auth_version, csreq,
        flags, last_modified)
    VALUES ('kTCCServiceScreenCapture', '$bundle_identifier', 0, 2, 4, 1, X'$requirement_hex', 0, $(date +%s))"
# The reminder, which macOS keeps by bundle identifier: a date far ahead
# silences it, as GitHub's runners silence it for their own agent.
screen_capture_approvals="$HOME/Library/Group Containers/group.com.apple.replayd/ScreenCaptureApprovals.plist"
mkdir -p "$(dirname "$screen_capture_approvals")"
defaults write "$screen_capture_approvals" "$bundle_identifier" -date "3024-01-01 00:00:00 +0000"
# Writes the preferences to disk, where replayd reads them.
killall cfprefsd 2> /dev/null || true

echo "== install test: opening the app"
# A stored account, whose refresh token the fake server's token endpoint takes.
mkdir -p "$desktop_app_home/.config/cyrano"
echo '{"email":"smoke-test@example.com","refresh_token":"fake-refresh-token"}' \
    > "$desktop_app_home/.config/cyrano/account.json"
# Cyrano as the AI provider, so that the desktop app runs against the fake
# server. It is not offered until its service opens: the configuration may
# choose it only in a build with the feature development-server-urls, with
# CYRANO_API_BASE_URL set, as it is here.
printf 'language = "en"\nai_provider = "cyrano"\n' > "$desktop_app_home/.config/cyrano/config.toml"
# Marks start at login as turned on already, so that the app, which runs from
# /Applications, registers no login item on the runner.
touch "$desktop_app_home/.config/cyrano/login-item-registered"
open \
    --env HOME="$desktop_app_home" \
    --env CYRANO_API_BASE_URL="http://$fake_server_address" \
    --env CYRANO_AUTH_BASE_URL="http://$fake_server_address" \
    --env CYRANO_SCRIPTED_MICROPHONE=1 \
    --env CYRANO_LOG_STATES=1 \
    --stderr "$desktop_app_log" \
    "$app"
desktop_app_pid=$(pgrep -n -f "^$app/Contents/MacOS/cyrano") || fail "the app did not start"
wait_until 30 "the AI support session's first state" logged_phase Idle
wait_until 30 "the opening of the overlay" desktop_app_window "Cyrano (guide)"
echo "install test: passed"

run_smoke_ai_support_session
