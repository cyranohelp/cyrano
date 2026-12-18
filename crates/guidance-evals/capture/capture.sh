#!/usr/bin/env bash
# Captures the Linux screenshots of the evals: for each script
# screenshots/<name>.sh given, or all of them, a fresh container of the
# desktop runs it, then the screen becomes screenshots/<name>.jpg and its
# targets screenshots/<name>.json. Watch it on vnc://localhost:5900.
set -euo pipefail
crate_directory="$(cd "$(dirname "$0")/.." && pwd)"
image=localhost/cyrano-guidance-evals-desktop
container=cyrano-guidance-evals-desktop

podman build --tag "$image" "$crate_directory/capture"

if [[ $# -gt 0 ]]; then
    screenshot_names=("$@")
else
    screenshot_names=()
    for script in "$crate_directory"/screenshots/*.sh; do
        screenshot_names+=("$(basename "$script" .sh)")
    done
fi

stop_container() {
    podman rm --force --time 0 "$container" > /dev/null 2>&1 || true
}
trap stop_container EXIT

for screenshot_name in "${screenshot_names[@]}"; do
    echo "capturing $screenshot_name"
    stop_container
    podman run --detach --rm --name "$container" --publish 127.0.0.1:5900:5900 \
        --volume "$crate_directory/screenshots:/screenshots" "$image" > /dev/null
    # The XFCE session is ready once its panel shows.
    until podman exec "$container" bash -c \
        'source /tmp/session-environment 2> /dev/null && xdotool search --onlyvisible --class xfce4-panel' \
        > /dev/null 2>&1; do
        sleep 0.5
    done
    sleep 3
    podman exec --user maria --workdir /home/maria "$container" bash -c "
        set -euo pipefail
        source screen-helpers.sh
        source /screenshots/$screenshot_name.sh
        sleep 1
        import -window root -quality 90 /screenshots/$screenshot_name.jpg
        python3 -c '
import json, sys
targets = {}
for line in open(\"/tmp/targets.jsonl\"):
    target = json.loads(line)
    targets[target[\"name\"]] = target[\"rect\"]
json.dump({\"platform\": \"linux\", \"scale_factor\": 1, \"targets\": targets}, sys.stdout, indent=2)
print()
' > /screenshots/$screenshot_name.json
    "
done
