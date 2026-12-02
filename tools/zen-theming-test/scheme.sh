#!/usr/bin/env bash
# Web pages' prefers-color-scheme follows Spectra's mode (the Zen loader's
# default-branch pref), in a real, headless Zen with a throwaway profile and
# a "system" that is dark (ui.systemUsesDarkTheme, as Stylix's dconf makes it).
# A local page reports matchMedia, an @media rule and its "change" events
# (live, no reload). Steps: no file → the system's (dark);
# zen.css light → light; dark → dark; zen-web.css alone light → light; files
# gone → the system's again; prefs.js (written at exit) never gets the pref; a content-override
# of your own (user.js) is left alone.
# Never your Zen, its profiles or your session:
#   env -u WAYLAND_DISPLAY -u DISPLAY -u HYPRLAND_INSTANCE_SIGNATURE \
#     nix develop -c dbus-run-session -- tools/zen-theming-test/scheme.sh [zen package]
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
[ -n "${DBUS_SESSION_BUS_ADDRESS:-}" ] || {
    echo "zen-scheme-test: run under dbus-run-session" >&2
    exit 1
}
[ -z "${WAYLAND_DISPLAY:-}${DISPLAY:-}${HYPRLAND_INSTANCE_SIGNATURE:-}" ] || {
    echo "zen-scheme-test: unset WAYLAND_DISPLAY, DISPLAY, HYPRLAND_INSTANCE_SIGNATURE" >&2
    exit 1
}
pkg=${1:-}
if [ -z "$pkg" ]; then
    bin=$(command -v zen-beta || command -v zen || true)
    [ -n "$bin" ] || {
        echo "zen-scheme-test: no zen-beta or zen on PATH; pass the package" >&2
        exit 1
    }
    pkg=$(dirname "$(dirname "$(readlink -f "$bin")")")
fi
launcher=$(find "$pkg/bin" -maxdepth 1 -type f -name 'zen*' | head -n1)
wrapped=$(grep -o "\"$pkg/bin/\.[^\"]*-wrapped\"" "$launcher" | tr -d '"')
gre=$(dirname "$(readlink -f "$wrapped")")

t=$(mktemp -d "${TMPDIR:-/tmp}/zs.XXXX")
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
port=${PORT:-18574}
node "$here/server.js" "$port" "$t/report" &
pids+=($!)

# Starts Zen on a fresh profile with `extra` user prefs; the page is spectra.test.
start() {
    rm -rf -- "$t/profile" "$t/report.spectra.test"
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
$1
EOF
    env -i HOME="$t/home" PATH="$PATH" LANG="${LANG:-C.UTF-8}" \
        XDG_CONFIG_HOME="$t/home/.config" XDG_CACHE_HOME="$t/home/.cache" \
        XDG_STATE_HOME="$t/state" XDG_RUNTIME_DIR="$t/home" \
        DBUS_SESSION_BUS_ADDRESS="$DBUS_SESSION_BUS_ADDRESS" MOZ_HEADLESS=1 \
        "$t/zen" --headless --no-remote --profile "$t/profile" http://spectra.test/ >"$t/zen.log" 2>&1 &
    pid=$!
    pids+=("$pid")
}
stop() {
    kill "$pid" 2>/dev/null || true
    wait "$pid" 2>/dev/null || true
}

fails=0
expect() {
    local name=$1 want=$2 media=light i
    [ "$want" = false ] || media=dark
    for i in $(seq 1 60); do
        if grep -qF "\"dark\":\"$want\",\"media\":\"$media\"" "$t/report.spectra.test" 2>/dev/null; then
            echo "ok   $name: dark=$want, @media $media"
            return
        fi
        sleep 0.5
    done
    echo "FAIL $name: wanted dark=$want, got $(cat "$t/report.spectra.test" 2>/dev/null || echo 'no report')"
    fails=$((fails + 1))
}
mode() { printf '/* spectra-mode: %s */\n:root {}\n' "$2" >"$t/$1"; }

start ""
expect "no file: the system's (dark)" true
mode zen.css light
expect "zen.css light" false
mode zen.css dark
expect "zen.css dark" true
mode zen.css light
expect "light again" false
rm "$t/zen.css"
expect "deleted: the system's again" true
mode zen-web.css light
expect "zen-web.css alone, light" false
rm "$t/zen-web.css"
expect "deleted: the system's again" true
mode zen.css light
expect "light before the check" false
# Seven flips on the same open page, each a "change" event (no reload).
if grep -qF '"changes":7' "$t/report.spectra.test"; then
    echo "ok   open page got 7 change events"
else
    echo "FAIL change events: $(cat "$t/report.spectra.test")"
    fails=$((fails + 1))
fi
stop
# The default branch is never saved.
if grep -qs content-override "$t/profile/prefs.js"; then
    echo "FAIL prefs.js has the pref"
    fails=$((fails + 1))
fi

# A content-override of your own wins over Spectra.
start 'user_pref("layout.css.prefers-color-scheme.content-override", 0);'
mode zen.css light
sleep 6
expect "your own override stays (dark)" true
stop

if [ "$fails" -gt 0 ]; then
    echo "zen-scheme-test: $fails failed; log:" >&2
    tail -n 20 "$t/zen.log" >&2
    exit 1
fi
echo "zen-scheme-test: all ok"
