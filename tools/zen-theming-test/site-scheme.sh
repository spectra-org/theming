#!/usr/bin/env bash
# How real sites react to a live light/dark switch in Zen (135): a headless
# Zen with a throwaway profile and the real network (public pages, no
# logins), a matchMedia probe (mm-probe/, a temporary add-on), and the
# content scheme flipped as the Spectra loader flips it. Prints per step;
# no pass/fail (sites change). Not a flake check: it needs the network.
# Never your Zen, its profiles or your session:
#   env -u WAYLAND_DISPLAY -u DISPLAY -u HYPRLAND_INSTANCE_SIGNATURE \
#     nix develop -c dbus-run-session -- tools/zen-theming-test/site-scheme.sh <url>...
# ZEN=<package> picks another Zen than the one on PATH.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
[ -n "${DBUS_SESSION_BUS_ADDRESS:-}" ] || {
    echo "zen-site-scheme: run under dbus-run-session" >&2
    exit 1
}
[ -z "${WAYLAND_DISPLAY:-}${DISPLAY:-}${HYPRLAND_INSTANCE_SIGNATURE:-}" ] || {
    echo "zen-site-scheme: unset WAYLAND_DISPLAY, DISPLAY, HYPRLAND_INSTANCE_SIGNATURE" >&2
    exit 1
}
[ "$#" -gt 0 ] || {
    echo "usage: site-scheme.sh <url>..." >&2
    exit 1
}
pkg=${ZEN:-}
if [ -z "$pkg" ]; then
    bin=$(command -v zen-beta || command -v zen || true)
    [ -n "$bin" ] || {
        echo "zen-site-scheme: no zen-beta or zen on PATH; set ZEN" >&2
        exit 1
    }
    pkg=$(dirname "$(dirname "$(readlink -f "$bin")")")
fi
launcher=$(find "$pkg/bin" -maxdepth 1 -type f -name 'zen*' | head -n1)

t=$(mktemp -d "${TMPDIR:-/tmp}/zss.XXXX")
zpid=
cleanup() {
    [ -z "$zpid" ] || kill "$zpid" 2>/dev/null || true
    wait 2>/dev/null || true
    rm -r -- "$t"
}
trap cleanup EXIT
mkdir -p "$t/home" "$t/state" "$t/profile"
mport=${MARIONETTE_PORT:-18597}
cat >"$t/profile/user.js" <<EOF
user_pref("browser.shell.checkDefaultBrowser", false);
user_pref("datareporting.policy.dataSubmissionEnabled", false);
user_pref("app.update.enabled", false);
user_pref("marionette.port", $mport);
user_pref("ui.systemUsesDarkTheme", 1);
user_pref("media.autoplay.default", 5);
EOF
env -i HOME="$t/home" PATH="$PATH" LANG=en_US.UTF-8 \
    XDG_CONFIG_HOME="$t/home/.config" XDG_CACHE_HOME="$t/home/.cache" \
    XDG_STATE_HOME="$t/state" XDG_RUNTIME_DIR="$t/home" \
    DBUS_SESSION_BUS_ADDRESS="$DBUS_SESSION_BUS_ADDRESS" MOZ_HEADLESS=1 MOZ_REMOTE_ALLOW_SYSTEM_ACCESS=1 \
    "$launcher" --headless --no-remote --marionette --profile "$t/profile" about:blank >"$t/zen.log" 2>&1 &
zpid=$!
for _ in $(seq 1 60); do
    node -e "require('net').connect($mport, '127.0.0.1').on('connect', () => process.exit(0)).on('error', () => process.exit(1))" && break
    sleep 0.5
done
node "$here/site-scheme.js" "$mport" "$here/mm-probe" "$@"
