#!/usr/bin/env bash
# What Dark Reader's "system" automation follows (133): matchMedia in its
# background page. A probe extension (scheme-ext/, a temporary add-on over
# Marionette) reports it next to a web page. Found: the page follows the
# content scheme the Zen loader sets from zen.css, the extension does not;
# it follows the system's scheme (what the settings portal says; here
# ui.systemUsesDarkTheme stands in for it), live with a "change" event.
# Steps: no file → both the system's (dark); zen.css light → page light,
# extension still dark; the system light → extension light (an event);
# dark again → dark (another).
# Never your Zen, its profiles or your session:
#   env -u WAYLAND_DISPLAY -u DISPLAY -u HYPRLAND_INSTANCE_SIGNATURE \
#     nix develop -c dbus-run-session -- tools/zen-theming-test/extension-scheme.sh [zen package]
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
[ -n "${DBUS_SESSION_BUS_ADDRESS:-}" ] || {
    echo "zen-extension-scheme: run under dbus-run-session" >&2
    exit 1
}
[ -z "${WAYLAND_DISPLAY:-}${DISPLAY:-}${HYPRLAND_INSTANCE_SIGNATURE:-}" ] || {
    echo "zen-extension-scheme: unset WAYLAND_DISPLAY, DISPLAY, HYPRLAND_INSTANCE_SIGNATURE" >&2
    exit 1
}
pkg=${1:-}
if [ -z "$pkg" ]; then
    bin=$(command -v zen-beta || command -v zen || true)
    [ -n "$bin" ] || {
        echo "zen-extension-scheme: no zen-beta or zen on PATH; pass the package" >&2
        exit 1
    }
    pkg=$(dirname "$(dirname "$(readlink -f "$bin")")")
fi
launcher=$(find "$pkg/bin" -maxdepth 1 -type f -name 'zen*' | head -n1)
wrapped=$(grep -o "\"$pkg/bin/\.[^\"]*-wrapped\"" "$launcher" | tr -d '"')
gre=$(dirname "$(readlink -f "$wrapped")")

t=$(mktemp -d "${TMPDIR:-/tmp}/ze.XXXX")
pids=()
cleanup() {
    for p in "${pids[@]}"; do kill "$p" 2>/dev/null || true; done
    wait 2>/dev/null || true
    rm -r -- "$t"
}
trap cleanup EXIT
mkdir -p "$t/home" "$t/state" "$t/profile"
cp -rs "$gre" "$t/gre"
chmod -R u+w "$t/gre"
for f in zen zen-bin; do cp --remove-destination "$gre/$f" "$t/gre/$f"; done
install -D -m 644 "$repo/apps/theming/zen/autoconfig.js" "$t/gre/defaults/pref/spectra-theming.js"
rm -f "$t/gre/spectra-theming.cfg"
sed -e "s|@file@|$t/zen.css|" -e "s|@web@|$t/zen-web.css|" -e "s|@vimium@|$t/vimium.css|" \
    "$repo/apps/theming/zen/loader.js" >"$t/gre/spectra-theming.cfg"
sed "s|\"$wrapped\"|\"$t/gre/zen\"|" "$launcher" >"$t/zen"
chmod +x "$t/zen"
port=${PORT:-18576}
mport=${MARIONETTE_PORT:-18577}
node "$here/server.js" "$port" "$t/report" &
pids+=($!)
cat >"$t/profile/user.js" <<EOF
user_pref("browser.shell.checkDefaultBrowser", false);
user_pref("datareporting.policy.dataSubmissionEnabled", false);
user_pref("app.update.enabled", false);
user_pref("marionette.port", $mport);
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
    DBUS_SESSION_BUS_ADDRESS="$DBUS_SESSION_BUS_ADDRESS" MOZ_HEADLESS=1 MOZ_REMOTE_ALLOW_SYSTEM_ACCESS=1 \
    "$t/zen" --headless --no-remote --marionette --profile "$t/profile" http://spectra.test/ >"$t/zen.log" 2>&1 &
pids+=($!)
for _ in $(seq 1 60); do
    node -e "require('net').connect($mport, '127.0.0.1').on('connect', () => process.exit(0)).on('error', () => process.exit(1))" && break
    sleep 0.5
done
node "$here/marionette.js" "$mport" install "$here/scheme-ext"

fails=0
# expect <name> <page dark> <extension dark> <change events seen by the extension>
expect() {
    local name=$1 page=$2 ext=$3 changes=$4 i
    for i in $(seq 1 60); do
        if grep -qF "\"dark\":\"$page\"" "$t/report.spectra.test" 2>/dev/null &&
            grep -qF "\"dark\":\"$ext\",\"changes\":\"$changes\"" "$t/report.ext.test" 2>/dev/null; then
            echo "ok   $name: page dark=$page, extension dark=$ext ($changes change events)"
            return
        fi
        sleep 0.5
    done
    echo "FAIL $name: wanted page dark=$page, extension dark=$ext after $changes changes; page $(cat "$t/report.spectra.test" 2>/dev/null || echo 'no report'), extension $(cat "$t/report.ext.test" 2>/dev/null || echo 'no report')"
    fails=$((fails + 1))
}
mode() { printf '/* spectra-mode: %s */\n:root {}\n' "$2" >"$t/$1"; }
system() { node "$here/marionette.js" "$mport" pref ui.systemUsesDarkTheme "$1"; }

expect "no file: the system's (dark)" true true 0
mode zen.css light
expect "zen.css light: the page only" false true 0
system 0
expect "the system light: the extension follows" false false 1
system 1
expect "the system dark again" false true 2
rm "$t/zen.css"
expect "zen.css gone: the page on the system's" true true 2

if [ "$fails" -gt 0 ]; then
    echo "zen-extension-scheme: $fails failed; log:" >&2
    tail -n 20 "$t/zen.log" >&2
    exit 1
fi
echo "zen-extension-scheme: all ok"
