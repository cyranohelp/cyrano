# shellcheck shell=bash
# The Ubuntu releases whose GNOME scripts/gnome-shell-tests.sh runs the tests
# on: 26.10 has GNOME 51, the latest; 26.04 GNOME 50, the oldest on whose
# Wayland Cyrano runs. CI runs a job for each, which scripts/select-ci-jobs.sh
# reads from here.
ubuntu_releases=(26.10 26.04)
