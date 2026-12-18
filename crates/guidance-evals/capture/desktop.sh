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
exec startxfce4
