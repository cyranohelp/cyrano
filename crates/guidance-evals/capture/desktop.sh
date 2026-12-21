#!/usr/bin/env bash
# The container's command: the X server at the evals' size, the XFCE session
# on it, and a VNC server on port 5900 through which the developer can watch.
set -euo pipefail

Xvfb "$DISPLAY" -screen 0 1728x1117x24 -nolisten tcp &
until xdpyinfo > /dev/null 2>&1; do sleep 0.1; done
xset s off -dpms

eval "$(dbus-launch --sh-syntax)"
export DBUS_SESSION_BUS_ADDRESS
# Kept for the capture scripts that `podman exec` starts, which do not
# inherit this environment.
echo "export DBUS_SESSION_BUS_ADDRESS='$DBUS_SESSION_BUS_ADDRESS'" > /tmp/session-environment

x11vnc -display "$DISPLAY" -forever -shared -nopw -rfbport 5900 -quiet > /dev/null 2>&1 &
# The panel's clock shows one moment, whenever a screen is captured, and
# stands still: the morning of Monday 7 December 2026, the day that the news
# site's header names, before the bill's due date and after the times of the
# webmail's messages of that day. Only the panel is given it: Chromium keeps
# the real time, by which the made-up sites' certificate is valid.
LD_PRELOAD=$(echo /usr/lib/*/faketime/libfaketime.so.1) FAKETIME="2026-12-07 11:20:00" \
    FAKETIME_ONLY_CMDS=xfce4-panel FAKETIME_DONT_FAKE_MONOTONIC=1 exec startxfce4
