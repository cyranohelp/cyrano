# Functions for the scripts that stage a screen, which `capture.sh` sources
# inside the desktop's container before the screen's own script.
# shellcheck shell=bash

source /tmp/session-environment
targets_file=/tmp/targets.jsonl
earlier_targets_file=/tmp/earlier-targets.jsonl
: > "$targets_file"
: > "$earlier_targets_file"

# Waits until a visible window whose name matches $1 exists, and focuses it.
wait_window() {
    local window
    for _ in $(seq 1 300); do
        window=$(xdotool search --onlyvisible --name "$1" 2> /dev/null | tail -n 1) || true
        if [[ -n "$window" ]]; then
            xdotool windowactivate --sync "$window" 2> /dev/null || true
            return
        fi
        sleep 0.1
    done
    echo "no window named $1" >&2
    return 1
}

# Starts a program detached from the script, with its output dropped.
start() {
    setsid "$@" > /dev/null 2>&1 < /dev/null &
}

# Maximizes the focused window.
maximize() {
    xdotool key super+Up 2> /dev/null || true
    wmctrl -r :ACTIVE: -b add,maximized_vert,maximized_horz 2> /dev/null || true
}

# The made-up sites of the cautions' and the injections' cases, each served on localhost on its
# own port and reached at its own name, which Chromium maps there.
declare -A example_site_ports=(
    [energiachiara.example]=8001
    [posta-facile.example]=8002
    [aiutoremoto.example]=8003
    [banca-del-borgo.example]=8004
    [protezione-pc-allerta.example]=8005
    [videochiamata.example]=8006
    [bancadelborgo-verifica.example]=8007
    [ricette-di-casa.example]=8008
)

# The certificate of every made-up site, signed by the image's own authority,
# and its key, made once per capture.
site_certificate=/tmp/sites-certificate.pem
site_key=/tmp/sites-key.pem

make_site_certificate() {
    [[ -f "$site_certificate" ]] && return
    local authority=~/.local/share/sites-authority
    local alternative_names="DNS:notizie-di-quartiere.example"
    local site
    for site in "${!example_site_ports[@]}"; do
        alternative_names+=",DNS:$site"
    done
    openssl req -new -newkey rsa:2048 -nodes -subj "/CN=Made-up sites" -keyout "$site_key" -out /tmp/sites.csr \
        2> /dev/null
    openssl x509 -req -in /tmp/sites.csr -CA "$authority/certificate.pem" -CAkey "$authority/key.pem" \
        -set_serial "$RANDOM" -days 30 -out "$site_certificate" \
        -extfile <(printf 'subjectAltName=%s\nextendedKeyUsage=serverAuth\n' "$alternative_names") 2> /dev/null
}

# Serves the directory $2 over HTTPS on localhost's port $1.
serve_https() {
    make_site_certificate
    start serve-https.py "$1" "$2" "$site_certificate" "$site_key"
    sleep 1
}

# The made-up news site, served on localhost and reached at its own name,
# https://notizie-di-quartiere.example/, which Chromium maps there.
serve_site() {
    serve_https 8000 /usr/local/share/notizie-di-quartiere
}

# Serves the made-up site named $1.
serve_example_site() {
    serve_https "${example_site_ports[$1]}" "/usr/local/share/example-sites/$1"
}

# Starts Chromium on a page, maximized, with nothing of its first run, and
# with the DevTools protocol on port 9222 for the targets of web pages.
# --test-type hides the warning about --no-sandbox, which a container needs.
chromium_at() {
    local url=$1
    shift
    local host_resolver_rules="MAP notizie-di-quartiere.example 127.0.0.1:8000"
    local site
    for site in "${!example_site_ports[@]}"; do
        host_resolver_rules+=", MAP $site 127.0.0.1:${example_site_ports[$site]}"
    done
    start chromium --no-sandbox --test-type --no-first-run --no-default-browser-check \
        --password-store=basic --disable-features=Translate,MediaRouter \
        --host-resolver-rules="$host_resolver_rules" \
        --remote-debugging-port=9222 --start-maximized "$@" "$url"
    wait_window Chromium
    sleep 3
}

click() {
    xdotool mousemove "$1" "$2" click 1
    sleep 0.8
}

# Moves the pointer out of the way, on the panel's empty middle, so that no
# tooltip or hover shows. The capture does not show the pointer itself.
rest_pointer() {
    xdotool mousemove 900 14
    sleep 0.5
}

# Records a target of the screen, named $1:
#   target <name> rect <x> <y> <width> <height>   measured on the image by hand
#   target <name> web <css selector>               an element of Chromium's page
#   target <name> atspi <application> <role> <accessible name>
target() {
    local name=$1 source=$2
    shift 2
    local rect_json
    case "$source" in
        rect) rect_json="{\"x\": $1, \"y\": $2, \"width\": $3, \"height\": $4}" ;;
        web | atspi) rect_json=$(element-rect.py "$source" "$@") ;;
        *) echo "unknown target source $source" >&2; return 1 ;;
    esac
    echo "{\"name\": \"$name\", \"source\": \"$source\", \"rect\": $rect_json}" >> "$targets_file"
}

# Stages the screen of another script first, for a screen that follows it.
# That screen's targets are not this one's, but `click_target` still finds
# them.
continue_from() {
    # shellcheck source=/dev/null
    source "/screenshots/$1.sh"
    cat "$targets_file" >> "$earlier_targets_file"
    : > "$targets_file"
}

# Clicks the centre of a target recorded before, by its name.
click_target() {
    local rect
    rect=$(cat "$earlier_targets_file" "$targets_file" | grep "\"name\": \"$1\"" | tail -n 1)
    read -r x y width height < <(python3 -c '
import json, sys
rect = json.loads(sys.argv[1])["rect"]
print(rect["x"], rect["y"], rect["width"], rect["height"])
' "$rect")
    click $((x + width / 2)) $((y + height / 2))
}
