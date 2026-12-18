#!/usr/bin/env bash
# The container's command: a system bus, then the desktop session of the user
# tester, with its session bus and a headless GNOME Shell on Wayland, until the
# container stops. `/tmp/desktop-session-environment` holds the desktop
# session's environment for the commands that `scripts/gnome-shell-tests.sh`
# runs in it, with the native Wayland window's title and the files where it
# writes its clicks and keys; the harness adds XWayland's display once GNOME Shell runs.
#
# Two virtual monitors, side by side, so that the primary one may be other
# than the first: 1920x1200, which every scale of the tests divides into whole
# logical pixels, and 1280x800. GNOME Shell runs in unsafe mode, so that the
# tests may move and press its pointer and press keys through
# `org.gnome.Shell.Eval`, and take screenshots through
# `org.gnome.Shell.Screenshot`.
set -euo pipefail

if [[ $(id -u) -eq 0 ]]; then
    # Without systemd as init, GNOME Shell uses its dummy login manager, which
    # it picks when /run/systemd/seats is missing; it asks the system bus for
    # logind and others, and copes when they are missing.
    rm -rf /run/systemd/seats
    # A restarted container, a new login, keeps the last desktop session's files.
    rm -f /run/dbus/pid
    mkdir -p /run/dbus
    dbus-daemon --system --fork
    # XWayland's socket directory, which Mutter needs writable.
    mkdir -p /tmp/.X11-unix
    chmod 1777 /tmp/.X11-unix
    exec runuser -u tester -- "$0"
fi

export XDG_RUNTIME_DIR=/tmp/runtime-tester
rm -rf /tmp/runtime-tester /tmp/desktop-session-environment
mkdir -m 700 "$XDG_RUNTIME_DIR"
export DBUS_SESSION_BUS_ADDRESS=unix:path=$XDG_RUNTIME_DIR/bus
export XDG_SESSION_TYPE=wayland XDG_CURRENT_DESKTOP=GNOME
export LIBGL_ALWAYS_SOFTWARE=1
dbus-daemon --session --address="$DBUS_SESSION_BUS_ADDRESS" --nofork --nopidfile --syslog-only &
until [[ -S $XDG_RUNTIME_DIR/bus ]]; do sleep 0.1; done
# The services that the session bus starts on demand, such as the desktop
# portal and its dialogs, find GNOME Shell's Wayland display.
dbus-update-activation-environment WAYLAND_DISPLAY=wayland-0
# Without PipeWire's realtime module in its clients, among them the desktop
# portal, to work around a defect of xdg-desktop-portal 1.21.1 that users
# meet too, with PipeWire's default configuration of its clients. In the
# portal's own process, the module asks the portal's Realtime interface for
# realtime scheduling with a blocking call, which only the portal's main
# thread answers; when a thread of the portal ends one of its PipeWire
# connections while that call waits, as after a screen cast's
# OpenPipeWireRemote, holding a lock that the main thread waits for, the
# portal answers nothing until libdbus gives the call up after 25 s. Seen
# with PipeWire 1.6.2 on Ubuntu 26.04 (GNOME 50), where it stalled the screen
# capturer's tests about once in two passes, and found from the portal's
# stacks while it was silent; the screen capturer's CALL_TIMEOUT says what
# users get. The containers have no RealtimeKit anyway.
mkdir -p ~/.config/pipewire/client.conf.d
echo 'context.properties = { module.rt = false }' > ~/.config/pipewire/client.conf.d/no-realtime.conf
# PipeWire, which carries the screen casts, and WirePlumber, which links a
# screen cast's stream to its reader, as a desktop session starts them.
pipewire > /tmp/pipewire.log 2>&1 &
# WirePlumber gives up at once if PipeWire does not answer yet, as on a slow
# machine.
until [[ -S $XDG_RUNTIME_DIR/pipewire-0 ]]; do sleep 0.1; done
wireplumber > /tmp/wireplumber.log 2>&1 &
# PipeWire's PulseAudio server, as a desktop session starts it: libwebrtc's
# audio devices, which a remote support session opens, go through it.
pipewire-pulse > /tmp/pipewire-pulse.log 2>&1 &
until [[ -S $XDG_RUNTIME_DIR/pulse/native ]]; do sleep 0.1; done
cat > /tmp/desktop-session-environment << ENVIRONMENT
export XDG_RUNTIME_DIR=$XDG_RUNTIME_DIR
export DBUS_SESSION_BUS_ADDRESS=$DBUS_SESSION_BUS_ADDRESS
export XDG_SESSION_TYPE=$XDG_SESSION_TYPE XDG_CURRENT_DESKTOP=$XDG_CURRENT_DESKTOP
export WAYLAND_DISPLAY=wayland-0 LIBGL_ALWAYS_SOFTWARE=1
export NATIVE_WAYLAND_WINDOW_TITLE="Native Wayland window"
export NATIVE_WAYLAND_WINDOW_CLICKS=/tmp/native-wayland-window-clicks
export NATIVE_WAYLAND_WINDOW_KEYS=/tmp/native-wayland-window-keys
ENVIRONMENT
# With its animations, which it turns off when it renders in software, as
# here: a real desktop session has them, and a window closing, as the
# desktop portal's dialogs, takes their time to leave the screen.
exec gnome-shell --headless --unsafe-mode --force-animations \
    --virtual-monitor 1920x1200 --virtual-monitor 1280x800 > /tmp/gnome-shell.log 2>&1
