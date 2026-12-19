# Sourced by deb-tests.sh, macos-app-tests.sh and windows-app-tests.sh: the
# smoke test's one AI support session against the fake server, the same on
# every platform, and the checks of what the fake server got. The sourcing
# script sets $tests_name, $desktop_app_log and $fake_server_log, and defines:
#
# - desktop_app_exit: prints how the desktop app exited, or fails while it runs;
# - press_shortcut and release_shortcut, of the default shortcut, F12, and F8
#   on Windows;
# - click_middle_of_screen, where the fake server's click step points.

fail() {
    echo "$tests_name: $1" >&2
    exit 1
}

# Runs the command until it succeeds, for at most $1 seconds, else fails
# saying that $2 did not happen. It also fails as soon as the desktop app exits.
wait_until() {
    local seconds=$1 description=$2
    shift 2
    local deadline=$((SECONDS + seconds)) desktop_app_exit_description
    until "$@" > /dev/null 2>&1; do
        if desktop_app_exit_description=$(desktop_app_exit); then
            fail "the desktop app exited, $desktop_app_exit_description, before $description"
        fi
        if ((SECONDS >= deadline)); then
            fail "$description did not happen within $seconds seconds"
        fi
        sleep 0.2
    done
}

# Whether the desktop app's log, past the lines already matched, has a state of
# the phase $1. If it has, the lines up to that state are matched, so that the
# phases must come in the order that they are waited for.
matched_lines=0
logged_phase() {
    local line
    line=$(tail -n "+$((matched_lines + 1))" "$desktop_app_log" |
        grep -n -m 1 -E "^cyrano: state: State \{ phase: $1[ ,]" | cut -d: -f1)
    [[ -n "$line" ]] || return 1
    matched_lines=$((matched_lines + line))
}

# One AI support session, from the shortcut to the end of the request, then the checks
# of the requests that the fake server got.
run_smoke_ai_support_session() {
    echo "== smoke test: holding the shortcut while speaking"
    press_shortcut
    wait_until 10 "listening" logged_phase "Listening"
    sleep 1
    release_shortcut
    wait_until 30 "the transcription" logged_phase "Transcribing"
    wait_until 30 "the first look" logged_phase "Looking"
    wait_until 30 "the click step" logged_phase "ClickStep"

    echo "== smoke test: clicking inside the step's target"
    # The mascot and the panel take a second to fly beside the target: then
    # the panel is not under the click.
    sleep 2
    click_middle_of_screen
    # The fake server answers done only after a click inside the target.
    wait_until 30 "the end of the request" logged_phase "Done"
    wait_until 10 "the end of the AI support session" logged_phase "Idle"

    # The desktop app reports each stream's usage, and ends the conversation, each
    # on a thread of its own.
    wait_until 10 "the report of the transcription stream's usage" \
        grep -q "^POST /v1/transcription-streams/usage 204$" "$fake_server_log"
    wait_until 10 "the report of a speech stream's usage" \
        grep -q "^POST /v1/speech-streams/usage 204$" "$fake_server_log"
    wait_until 10 "the end of the conversation" \
        grep -q "^POST /v1/conversations/end 204$" "$fake_server_log"
    local expected_request
    for expected_request in "POST /oauth2/token" "GET /v1/account" "POST /v1/transcription-streams" \
        "POST /v1/speech-streams"; do
        grep -q "^$expected_request 200$" "$fake_server_log" || fail "the fake server got no $expected_request"
    done
    grep -q "^Realtime: heard [0-9]* appends of audio, then the commit$" "$fake_server_log" ||
        fail "the fake server heard no transcription stream to its end"
    grep -q "^Realtime: read [0-9]* characters aloud$" "$fake_server_log" ||
        fail "the fake server read no text aloud"
    local guidance_requests
    guidance_requests=$(grep -c "^POST /v1/guidance 200$" "$fake_server_log" || true)
    [[ $guidance_requests -eq 2 ]] || fail "the fake server got $guidance_requests guidance requests, not 2"
    if grep -v -E "( 20[04]$|^Realtime: (heard|read) |^cyrano-fake-server: listening)" "$fake_server_log"; then
        fail "the fake server refused a request"
    fi
    echo "smoke test: passed"
}
