#!/usr/bin/env bash
# Every check of the repository: those whose result is the same on every system
# (scripts/qa/system-independent-checks.sh), those whose result depends on it
# (scripts/qa/system-dependent-checks.sh) and, on Linux, the tests that need
# GNOME Shell (scripts/gnome-shell-tests.sh). `mise run qa` runs it. CI runs the
# three in jobs of their own, on the systems that each needs: see
# .github/workflows/_qa.yml.
set -euo pipefail
cd "$(dirname "$0")/.."

scripts/qa/system-independent-checks.sh
scripts/qa/system-dependent-checks.sh
# In containers of GNOME Shell, with Podman or Docker: on macOS the QA leaves
# them to `mise run test:gnome-shell`, as it leaves the display tests.
if [[ "$(uname -s)" == Linux ]]; then
    echo "== tests that need GNOME Shell"
    scripts/gnome-shell-tests.sh
else
    echo "== tests that need GNOME Shell: skipped on macOS (mise run test:gnome-shell runs them)"
fi
