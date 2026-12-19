#!/usr/bin/env bash
# Every check of the repository: those whose result is the same on every system
# (scripts/qa/system-independent-checks.sh), those whose result depends on it
# (scripts/qa/system-dependent-checks.sh) and, on Linux, the tests that need
# GNOME Shell (scripts/gnome-shell-tests.sh). `mise run qa` runs it. CI runs the
# three in jobs of their own, on the systems that each needs: see
# .github/workflows/_qa.yml.
#
# On Windows it runs in Git Bash, and leaves the first to the QA of the other
# systems.
set -euo pipefail
cd "$(dirname "$0")/.."

case "$(uname -s)" in
    MINGW* | MSYS*) echo "== system-independent checks: skipped on Windows" ;;
    *) scripts/qa/system-independent-checks.sh ;;
esac
scripts/qa/system-dependent-checks.sh
# In containers of GNOME Shell, with Podman or Docker: elsewhere the QA leaves
# them to `mise run test:gnome-shell`, as it leaves the display tests.
if [[ "$(uname -s)" == Linux ]]; then
    echo "== tests that need GNOME Shell"
    scripts/gnome-shell-tests.sh
else
    echo "== tests that need GNOME Shell: skipped outside Linux (mise run test:gnome-shell runs them)"
fi
