# shellcheck shell=bash
# The packages whose tests need GNOME Shell on Wayland, in their
# tests/on_gnome_shell.rs: scripts/gnome-shell-tests.sh runs them, and
# scripts/display-tests.sh leaves the packages out, since no GNOME Shell runs
# under Xvfb. A package listed here has no other test that needs a display.
gnome_shell_test_packages=(cyrano-gnome-shell-pointer-observer cyrano-screen-cast-portal-screen-capturer
    cyrano-libwebrtc-helper-call-receiver cyrano-ui)
