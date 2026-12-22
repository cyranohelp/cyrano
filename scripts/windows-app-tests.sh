#!/usr/bin/env bash
# The install test and the smoke test of the desktop app's setup program, on
# Windows 11 x64, in Git Bash, on the display of an interactive session, whose
# pointer and keyboard it uses, as GitHub's Windows runners have one. `mise run
# test:windows-app` runs it.
#
# 1. Builds the desktop app, with the feature development-server-urls, which a
#    release never has, and the fake server, installs Inno Setup
#    (packaging/windows/install-inno-setup.ps1), and makes two setup
#    programs of the same build, 0.0.0 and 0.0.1.
# 2. The install test: runs the first silently, as the user who runs the
#    tests, checks what it installed (Cyrano.exe in Local AppData's
#    Programs\Cyrano, the Start menu entry, the run key's value, the entry of
#    the installed apps), and that it started the desktop app, whose first
#    start opens the setup wizard. Then the update: runs the second over the
#    running desktop app, which it must close, and start again once updated.
# 3. The smoke test: starts the installed desktop app with a stored account, and
#    drives it through one AI support session against the fake server, with
#    synthetic presses of the shortcut and a synthetic click, reading what it
#    did from the states that it logs.
# 4. The uninstall test: runs the uninstaller silently while the desktop app
#    runs, and checks that it ended the desktop app and removed all that the
#    setup program installed, and left the desktop app's configuration.
#
# The setup program and the desktop app run in a profile of the tests' own,
# through USERPROFILE, from which Windows makes the user's folders: the
# program, its Start menu entry and the desktop app's configuration stay
# there. The setup program still writes the user's own registry, the run key's
# value and the entry of the installed apps: the tests refuse to run where
# Cyrano is installed already, which they would replace, and uninstall it when
# they end. The desktop app records with the scripted microphone, so it needs
# no microphone, nor the permission of one.
set -euo pipefail
cd "$(dirname "$0")/.."

case "$(uname -s)" in
    MINGW* | MSYS*) ;;
    *)
        echo "Windows app tests: only on Windows, in Git Bash" >&2
        exit 1
        ;;
esac

# The arguments of Windows's programs, such as /VERYSILENT, are not paths
# for Git Bash to translate: the script gives them Windows's paths itself.
export MSYS2_ARG_CONV_EXCL='*'

tests_name="Windows app tests"
fake_server_address=127.0.0.1:8787
# F8, the default shortcut on Windows, as a virtual key.
shortcut_virtual_key=0x77
# The setup program's AppId, as Windows names its entry of the installed apps.
uninstall_key='Software\Microsoft\Windows\CurrentVersion\Uninstall\{E6EFE8C4-6EF1-49C1-9127-3DA2C46310FE}_is1'
run_key='Software\Microsoft\Windows\CurrentVersion\Run'
# Where the workflow takes the screen from, when a test fails.
failure_screenshot=target/windows-app-tests-failure.png
desktop_app_pid=
background_pids=()
installed=false

desktop() {
    powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass \
        -File "$(cygpath -w scripts/windows-app-tests/desktop.ps1)" "$@" | tr -d '\r'
}

if desktop HasRegistryKey "$uninstall_key" || [[ -n "$(desktop RegistryString "$run_key" Cyrano)" ]]; then
    echo "$tests_name: Cyrano is installed for this user already, and the tests would replace it: uninstall it" \
        "first, from Settings, Apps, Installed apps, or delete the run key's value Cyrano" >&2
    exit 1
fi

work_directory=$(mktemp -d)
desktop_app_home=$work_directory/home
mkdir "$desktop_app_home"
tests_profile=$(cygpath -w -l "$desktop_app_home")
desktop_app_log=$work_directory/desktop-app.log
fake_server_log=$work_directory/fake-server.log
# The folders of the tests' profile.
{ read -r local_app_data && read -r start_menu_programs; } < <(USERPROFILE=$tests_profile desktop KnownFolders)
install_directory="$local_app_data\\Programs\\Cyrano"
installed_desktop_app="$install_directory\\Cyrano.exe"
start_menu_entry="$start_menu_programs\\Cyrano.lnk"

uninstall() {
    USERPROFILE=$tests_profile "$(cygpath -u "$install_directory\\unins000.exe")" /VERYSILENT /SUPPRESSMSGBOXES /NORESTART
}

cleanup() {
    local status=$?
    if [[ $status -ne 0 ]]; then
        desktop Screenshot "$(cygpath -w "$failure_screenshot")" || true
    fi
    if [[ -n "$desktop_app_pid" ]]; then
        kill "$desktop_app_pid" 2> /dev/null || true
    fi
    if [[ $installed == true ]]; then
        desktop StopProcesses "$installed_desktop_app" || true
        uninstall || true
        # The uninstaller goes on in a copy of its own.
        sleep 5
        # What a setup program that failed halfway, or its uninstaller, left of
        # the user's registry, which held no Cyrano before the tests.
        reg delete "HKCU\\$run_key" /v Cyrano /f > /dev/null 2>&1 || true
        reg delete "HKCU\\$uninstall_key" /f > /dev/null 2>&1 || true
    fi
    if [[ ${#background_pids[@]} -gt 0 ]]; then
        kill "${background_pids[@]}" 2> /dev/null || true
    fi
    echo "== the fake server's log"
    cat "$fake_server_log" 2> /dev/null || true
    if [[ $status -ne 0 ]]; then
        echo "== the desktop app's log"
        cat "$desktop_app_log" 2> /dev/null || true
    fi
    rm -rf "$work_directory"
}
trap cleanup EXIT

source scripts/smoke-test-ai-support-session.sh

desktop_app_exit() {
    [[ -n "$desktop_app_pid" ]] && ! kill -0 "$desktop_app_pid" 2> /dev/null && echo "its log below"
}

press_shortcut() {
    desktop PressKey "$shortcut_virtual_key"
}

release_shortcut() {
    desktop ReleaseKey "$shortcut_virtual_key"
}

click_middle_of_screen() {
    desktop ClickMiddleOfScreen
}

# Whether the desktop app runs from its installation, with the argument $1 when
# given.
installed_desktop_app_runs() {
    desktop Processes "$installed_desktop_app" | grep -q -e "${1:-.}"
}

installed_desktop_app_stopped() {
    ! installed_desktop_app_runs
}

# The ID of the installed desktop app's process without arguments, the desktop
# app's own rather than its setup wizard's or its settings window's.
installed_desktop_app_process_id() {
    desktop Processes "$installed_desktop_app" | grep -v -e ' --' | cut -d ' ' -f 1 | grep .
}

uninstall_entry_removed() {
    ! desktop HasRegistryKey "$uninstall_key"
}

installation_removed() {
    [[ ! -e "$(cygpath -u "$install_directory")" ]]
}

# Whether the process $1 ended.
process_ended() {
    ! kill -0 "$1" 2> /dev/null
}

# Runs the setup program $1 silently, with the tests' profile, which it passes
# on to the desktop app that it starts.
run_setup_program() {
    USERPROFILE=$tests_profile "$1" /VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP- ||
        fail "the setup program $(basename "$1") exited with $?"
}

echo "== building the desktop app and the fake server"
# The prebuilt libwebrtc of scripts/libwebrtc-pin.sh, verified.
LK_CUSTOM_WEBRTC=$(scripts/fetch-libwebrtc.sh)
export LK_CUSTOM_WEBRTC
cargo build --release --locked -p cyrano --features development-server-urls
cargo build --release --locked -p cyrano-fake-server
powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass \
    -File "$(cygpath -w packaging/windows/install-inno-setup.ps1)"
# Never released: their versions only need to differ.
for version in 0.0.0 0.0.1; do
    powershell.exe -NoProfile -NonInteractive -ExecutionPolicy Bypass \
        -File "$(cygpath -w packaging/windows/make-setup-program.ps1)" "$version" \
        "$(cygpath -w target/release/cyrano.exe)" "$(cygpath -w "$work_directory")" > /dev/null
done
# The sizes of the executable and of the setup program, to follow in CI's log.
ls -l target/release/cyrano.exe "$work_directory/CyranoSetup-0.0.0.exe"

echo "== starting the fake server"
target/release/cyrano-fake-server "$fake_server_address" > "$fake_server_log" 2>&1 &
background_pids+=($!)
wait_until 10 "the fake server's start" grep -q "listening" "$fake_server_log"

echo "== install test: running the setup program silently"
installed=true
run_setup_program "$work_directory/CyranoSetup-0.0.0.exe"
[[ -f "$(cygpath -u "$installed_desktop_app")" ]] || fail "the setup program installed no $installed_desktop_app"
[[ -f "$(cygpath -u "$start_menu_entry")" ]] || fail "the setup program made no Start menu entry $start_menu_entry"
run_value=$(desktop RegistryString "$run_key" Cyrano)
[[ "$run_value" == "String \"$installed_desktop_app\"" ]] ||
    fail "the run key's value Cyrano is '$run_value', not the quoted path of $installed_desktop_app as REG_SZ"
for expected_value in "DisplayName:String Cyrano" "Publisher:String Cyrano" "DisplayVersion:String 0.0.0"; do
    value=$(desktop RegistryString "$uninstall_key" "${expected_value%%:*}")
    [[ "$value" == "${expected_value#*:}" ]] ||
        fail "the entry of the installed apps has ${expected_value%%:*} '$value', not '${expected_value#*:}'"
done
wait_until 30 "the setup wizard's start, at the desktop app's first start" installed_desktop_app_runs --setup-wizard
setup_wizard_process_id=$(desktop Processes "$installed_desktop_app" | grep -e --setup-wizard | cut -d ' ' -f 1)
wait_until 30 "the opening of the setup wizard" desktop ProcessHasWindow "$setup_wizard_process_id"
[[ -f "$desktop_app_home/AppData/Local/Cyrano/setup-unfinished" ]] ||
    fail "the desktop app that the setup program started did not run in the tests' profile"
echo "install test: passed"

echo "== install test: updating the running desktop app"
previous_process_id=$(installed_desktop_app_process_id)
[[ -n "$previous_process_id" ]] || fail "the desktop app that the setup program started does not run"
run_setup_program "$work_directory/CyranoSetup-0.0.1.exe"
version=$(desktop RegistryString "$uninstall_key" DisplayVersion)
[[ "$version" == "String 0.0.1" ]] || fail "the entry of the installed apps has the version '$version' after the update"
wait_until 30 "the start of the updated desktop app" installed_desktop_app_process_id
process_id=$(installed_desktop_app_process_id)
[[ "$process_id" != "$previous_process_id" ]] || fail "the update did not close the running desktop app"
echo "update test: passed"

echo "== smoke test: starting the installed desktop app"
desktop StopProcesses "$installed_desktop_app"
wait_until 10 "the end of the desktop app" installed_desktop_app_stopped
# A stored account, whose refresh token the fake server's token endpoint
# takes, and Cyrano as the AI provider, so that the desktop app runs against
# the fake server. It is not offered until its service opens: the
# configuration may choose it only with CYRANO_API_BASE_URL set, as it is here.
# The setup wizard ended.
configuration_directory=$desktop_app_home/AppData/Local/Cyrano
rm -f "$configuration_directory/setup-unfinished"
echo '{"email":"smoke-test@example.com","refresh_token":"fake-refresh-token"}' > "$configuration_directory/account.json"
printf 'language = "en"\nai_provider = "cyrano"\n' > "$configuration_directory/config.toml"
USERPROFILE=$tests_profile \
    CYRANO_API_BASE_URL="http://$fake_server_address" \
    CYRANO_AUTH_BASE_URL="http://$fake_server_address" \
    CYRANO_SCRIPTED_MICROPHONE=1 \
    CYRANO_LOG_STATES=1 \
    "$(cygpath -u "$installed_desktop_app")" 2> "$desktop_app_log" &
desktop_app_pid=$!
wait_until 30 "the AI support session's first state" logged_phase Idle
wait_until 30 "the opening of the overlay" desktop HasWindow "Cyrano (guide)"

run_smoke_ai_support_session

echo "== uninstall test: running the uninstaller silently while the desktop app runs"
# From here the desktop app must end.
smoke_test_desktop_app_pid=$desktop_app_pid
desktop_app_pid=
uninstall || fail "the uninstaller exited with $?"
# The uninstaller goes on in a copy of its own.
wait_until 30 "the removal of the entry of the installed apps" uninstall_entry_removed
installed=false
wait_until 10 "the end of the desktop app" process_ended "$smoke_test_desktop_app_pid"
[[ -z "$(desktop Processes "$installed_desktop_app")" ]] || fail "the uninstaller left the desktop app running"
wait_until 10 "the removal of the installation" installation_removed
[[ ! -e "$(cygpath -u "$start_menu_entry")" ]] || fail "the uninstaller left the Start menu entry"
[[ -z "$(desktop RegistryString "$run_key" Cyrano)" ]] || fail "the uninstaller left the run key's value"
[[ -f "$configuration_directory/config.toml" ]] || fail "the uninstaller removed the desktop app's configuration"
echo "uninstall test: passed"
