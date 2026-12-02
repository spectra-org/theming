#!/usr/bin/env bash
# Mail-like frames in Zen (116 addendum): with the content scheme dark, a
# frame (srcdoc, same-origin src, about:blank + document.write) sees
# prefers-color-scheme: dark; zen.css's light_frames block
# (`iframe { color-scheme: light }` for the listed domains) makes it see light
# while the page itself stays dark, on that domain only. Real, headless Zen,
# throwaway profile, a local server (no network).
# Never your Zen, its profiles or your session:
#   env -u WAYLAND_DISPLAY -u DISPLAY -u HYPRLAND_INSTANCE_SIGNATURE \
#     nix develop -c dbus-run-session -- tools/zen-theming-test/light-frames.sh [zen package]
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
[ -n "${DBUS_SESSION_BUS_ADDRESS:-}" ] || {
    echo "zen-light-frames-test: run under dbus-run-session" >&2
    exit 1
}
[ -z "${WAYLAND_DISPLAY:-}${DISPLAY:-}${HYPRLAND_INSTANCE_SIGNATURE:-}" ] || {
    echo "zen-light-frames-test: unset WAYLAND_DISPLAY, DISPLAY, HYPRLAND_INSTANCE_SIGNATURE" >&2
    exit 1
}
pkg=${1:-}
if [ -z "$pkg" ]; then
    bin=$(command -v zen-beta || command -v zen || true)
    [ -n "$bin" ] || {
        echo "zen-light-frames-test: no zen-beta or zen on PATH; pass the package" >&2
        exit 1
    }
    pkg=$(dirname "$(dirname "$(readlink -f "$bin")")")
fi
launcher=$(find "$pkg/bin" -maxdepth 1 -type f -name 'zen*' | head -n1)
wrapped=$(grep -o "\"$pkg/bin/\.[^\"]*-wrapped\"" "$launcher" | tr -d '"')
gre=$(dirname "$(readlink -f "$wrapped")")

t=$(mktemp -d "${TMPDIR:-/tmp}/zlf.XXXX")
pids=()
cleanup() {
    for p in "${pids[@]}"; do kill "$p" 2>/dev/null || true; done
    wait 2>/dev/null || true
    rm -r -- "$t"
}
trap cleanup EXIT
mkdir -p "$t/home" "$t/state"
cp -rs "$gre" "$t/gre"
chmod -R u+w "$t/gre"
for f in zen zen-bin; do cp --remove-destination "$gre/$f" "$t/gre/$f"; done
install -D -m 644 "$repo/apps/theming/zen/autoconfig.js" "$t/gre/defaults/pref/spectra-theming.js"
rm -f "$t/gre/spectra-theming.cfg"
sed -e "s|@file@|$t/zen.css|" -e "s|@web@|$t/zen-web.css|" -e "s|@vimium@|$t/vimium.css|" \
    "$repo/apps/theming/zen/loader.js" >"$t/gre/spectra-theming.cfg"
sed "s|\"$wrapped\"|\"$t/gre/zen\"|" "$launcher" >"$t/zen"
chmod +x "$t/zen"
port=${PORT:-18575}
node "$here/server.js" "$port" "$t/report" &
pids+=($!)

# Two tabs: the listed domain (.test: mail.proton.me itself is HSTS-preloaded) and another site.
start() {
    rm -rf -- "$t/profile"
    rm -f -- "$t"/report.*
    mkdir -p "$t/profile"
    cat >"$t/profile/user.js" <<EOF
user_pref("browser.shell.checkDefaultBrowser", false);
user_pref("datareporting.policy.dataSubmissionEnabled", false);
user_pref("app.update.enabled", false);
user_pref("network.proxy.type", 1);
user_pref("network.proxy.http", "127.0.0.1");
user_pref("network.proxy.http_port", $port);
user_pref("network.proxy.ssl", "127.0.0.1");
user_pref("network.proxy.ssl_port", 9);
user_pref("network.proxy.allow_hijacking_localhost", true);
user_pref("dom.security.https_first", false);
user_pref("ui.systemUsesDarkTheme", 1);
EOF
    env -i HOME="$t/home" PATH="$PATH" LANG="${LANG:-C.UTF-8}" \
        XDG_CONFIG_HOME="$t/home/.config" XDG_CACHE_HOME="$t/home/.cache" \
        XDG_STATE_HOME="$t/state" XDG_RUNTIME_DIR="$t/home" \
        DBUS_SESSION_BUS_ADDRESS="$DBUS_SESSION_BUS_ADDRESS" MOZ_HEADLESS=1 \
        "$t/zen" --headless --no-remote --profile "$t/profile" \
        http://mail.proton.test/frames http://other.test/frames http://inbox.proton.test/proton-mail >"$t/zen.log" 2>&1 &
    pid=$!
    pids+=("$pid")
}
stop() {
    kill "$pid" 2>/dev/null || true
    wait "$pid" 2>/dev/null || true
}

fails=0
expect() {
    local name=$1 host=$2 want=$3 i
    for i in $(seq 1 60); do
        if grep -qF "$want" "$t/report.$host" 2>/dev/null; then
            echo "ok   $name"
            return
        fi
        sleep 0.5
    done
    echo "FAIL $name: wanted $want, got $(cat "$t/report.$host" 2>/dev/null || echo 'no report')"
    fails=$((fails + 1))
}
# zen.css with a mode line and an optional extra block.
sheet() { printf '/* spectra-mode: %s */\n:root {}\n%s\n' "$1" "${2:-}" >"$t/zen.css"; }
# What the template renders for light_frames = ["mail.proton.test"].
rule='@-moz-document domain("mail.proton.test") { iframe:not(#spectra) { color-scheme: light !important; } }'
dark='"srcdoc":"dark/dark","src":"dark/dark","blank":"dark/dark"'
light='"srcdoc":"light/light","src":"light/light","blank":"light/light"'

start
sheet dark
expect "dark, no rule: proton frames dark" mail.proton.test "\"parent\":\"dark\",$dark"
expect "dark, no rule: other frames dark" other.test "\"parent\":\"dark\",$dark"
sheet dark "$rule"
expect "dark + rule: proton page dark, its frames light" mail.proton.test "\"parent\":\"dark\",$light"
expect "dark + rule: another site's frames stay dark" other.test "\"parent\":\"dark\",$dark"
expect "dark + rule: a frame's own color-scheme loses to the rule" mail.proton.test '"own":"light/light"'
sheet light "$rule"
expect "light + rule: everything light" mail.proton.test "\"parent\":\"light\",$light"
sheet dark
expect "rule gone: frames dark again, live" mail.proton.test "\"parent\":\"dark\",$dark"

# The proton style's mail rules (web/mail.rs, `theme` mode; the frame's scheme
# is light in theme mode, Spectra's mode in filter mode), with base #24273a,
# text #cad3f5, link #8aadf4, for the third tab's site.
mailrules() {
    cat <<CSS
@-moz-document domain("inbox.proton.test") {
.message-content, .message-content .bg-norm { background-color: #24273a !important; }
.message-content .message-iframe iframe { color-scheme: $1; background-color: #24273a !important; }
html:has(> body > #proton-root) { color-scheme: dark; }
html:has(> body > #proton-root), html:has(> body > #proton-root) > body { background-color: #24273a !important; color: #cad3f5 !important; }
#proton-root { color: #cad3f5; }
#proton-root a:not([style*="color"]) { color: #8aadf4; }
}
CSS
}
sheet dark "$(mailrules dark)"
expect "mail, frame follows the page (old): a newsletter's own dark CSS fires" inbox.proton.test '"a":{"dark":true,"bg":"rgb(0, 0, 0)"'
sheet dark "$(mailrules light)"
expect "mail, theme: the newsletter keeps its own light design" inbox.proton.test '"a":{"dark":false,"bg":"rgb(255, 255, 255)","text":"rgb(34, 34, 34)"'
expect "mail, theme: a mail without colours gets Spectra's text and background" inbox.proton.test '"b":{"dark":false,"bg":"rgba(0, 0, 0, 0)","text":"rgb(202, 211, 245)","pageBg":"rgb(36, 39, 58)"'
stop

if [ "$fails" -gt 0 ]; then
    echo "zen-light-frames-test: $fails failed; log:" >&2
    tail -n 20 "$t/zen.log" >&2
    exit 1
fi
echo "zen-light-frames-test: all ok"
