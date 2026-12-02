#!/usr/bin/env bash
# The vimium target end to end in a real, headless Zen with a throwaway
# profile and the real Vimium: `spectra-theming serve` (temp config and state)
# writes vimium.css; the Zen loader registers it; vimium.js presses `f` and
# `o` over Marionette and reads the hint markers and the Vomnibar (Vimium's
# moz-extension page in its iframe), each with an author `!important` rule on
# top, as your userDefinedLinkHintCss. Steps: no file → Vimium's/your look;
# serve → Spectra's; theme.json changed (also to light) → the new ones;
# `spectra-theming off` → yours again; Spectra's steps with Zen preferring
# light and dark, and in each the page around the Vomnibar and the HUD stays
# unchanged (screenshots; VIMIUM_SHOTS=<dir> keeps them). Every request goes to a local server
# (proxy setting). Never your Zen, its profiles or your session:
#   env -u WAYLAND_DISPLAY -u DISPLAY -u HYPRLAND_INSTANCE_SIGNATURE \
#     nix develop -c dbus-run-session -- tools/zen-theming-test/vimium.sh [zen package] [vimium .xpi]
# The package as in run.sh; the XPI defaults to a vimium_ff in the store (the
# firefox-addons one a Zen config installs).
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
[ -n "${DBUS_SESSION_BUS_ADDRESS:-}" ] || {
    echo "vimium-test: run under dbus-run-session" >&2
    exit 1
}
[ -z "${WAYLAND_DISPLAY:-}${DISPLAY:-}${HYPRLAND_INSTANCE_SIGNATURE:-}" ] || {
    echo "vimium-test: unset WAYLAND_DISPLAY, DISPLAY, HYPRLAND_INSTANCE_SIGNATURE" >&2
    exit 1
}
pkg=${1:-}
if [ -z "$pkg" ]; then
    bin=$(command -v zen-beta || command -v zen || true)
    [ -n "$bin" ] || {
        echo "vimium-test: no zen-beta or zen on PATH; pass the package" >&2
        exit 1
    }
    pkg=$(dirname "$(dirname "$(readlink -f "$bin")")")
fi
xpi=${2:-$(find /nix/store -maxdepth 1 -name '*-vimium_ff-*.xpi' -type f 2>/dev/null | head -n1)}
[ -n "$xpi" ] || {
    echo "vimium-test: no vimium_ff XPI in the store; pass one" >&2
    exit 1
}
launcher=$(find "$pkg/bin" -maxdepth 1 -type f -name 'zen*' | head -n1)
wrapped=$(grep -o "\"$pkg/bin/\.[^\"]*-wrapped\"" "$launcher" | tr -d '"')
gre=$(dirname "$(readlink -f "$wrapped")")

t=$(mktemp -d "${TMPDIR:-/tmp}/zv.XXXX")
pids=()
cleanup() {
    for p in "${pids[@]}"; do kill "$p" 2>/dev/null || true; done
    wait 2>/dev/null || true
    rm -r -- "$t"
}
trap cleanup EXIT
(cd "$repo" && cargo build -q -p spectra-theming)
theming="${CARGO_TARGET_DIR:-$repo/target}/debug/spectra-theming"
state="$t/state/spectra"
mkdir -p "$t/home" "$state" "$t/profile/extensions"
printf '[targets.vimium]\n' >"$t/theming.toml"
cp "$xpi" "$t/profile/extensions/{d7742d87-e61d-4b78-b8a1-b469842139fa}.xpi"

cp -rs "$gre" "$t/gre"
chmod -R u+w "$t/gre"
for f in zen zen-bin; do cp --remove-destination "$gre/$f" "$t/gre/$f"; done
install -D -m 644 "$repo/apps/theming/zen/autoconfig.js" "$t/gre/defaults/pref/spectra-theming.js"
# A Zen built with the loader links its own copy here.
rm -f "$t/gre/spectra-theming.cfg"
sed -e "s|@file@|$state/theming/zen.css|" -e "s|@web@|$state/theming/zen-web.css|" \
    -e "s|@vimium@|$state/theming/vimium.css|" \
    "$repo/apps/theming/zen/loader.js" >"$t/gre/spectra-theming.cfg"
sed "s|\"$wrapped\"|\"$t/gre/zen\"|" "$launcher" >"$t/zen"
chmod +x "$t/zen"
port=${PORT:-18574}
mport=${MARIONETTE_PORT:-18575}
node "$here/server.js" "$port" "$t/report" &
pids+=($!)
cat >"$t/profile/user.js" <<EOF
user_pref("browser.shell.checkDefaultBrowser", false);
user_pref("datareporting.policy.dataSubmissionEnabled", false);
user_pref("app.update.enabled", false);
user_pref("extensions.autoDisableScopes", 0);
user_pref("extensions.enabledScopes", 15);
user_pref("marionette.port", $mport);
user_pref("network.proxy.type", 1);
user_pref("network.proxy.http", "127.0.0.1");
user_pref("network.proxy.http_port", $port);
user_pref("network.proxy.ssl", "127.0.0.1");
user_pref("network.proxy.ssl_port", 9);
user_pref("network.proxy.allow_hijacking_localhost", true);
user_pref("dom.security.https_first", false);
user_pref("dom.security.https_only_mode", false);
EOF
run_env=(env -i HOME="$t/home" PATH="$PATH" LANG="${LANG:-C.UTF-8}"
    XDG_CONFIG_HOME="$t/home/.config" XDG_CACHE_HOME="$t/home/.cache"
    XDG_STATE_HOME="$t/state" XDG_RUNTIME_DIR="$t/home" SPECTRA_THEMING_CONFIG="$t/theming.toml"
    DBUS_SESSION_BUS_ADDRESS="$DBUS_SESSION_BUS_ADDRESS")
# System access: vimium.js sets the preferred scheme from the chrome context.
"${run_env[@]}" MOZ_HEADLESS=1 MOZ_REMOTE_ALLOW_SYSTEM_ACCESS=1 "$t/zen" --headless --no-remote --marionette --profile "$t/profile" \
    about:blank >"$t/zen.log" 2>&1 &
pids+=($!)
for _ in $(seq 1 60); do
    node -e "require('net').connect($mport, '127.0.0.1').on('connect', () => process.exit(0)).on('error', () => process.exit(1))" && break
    sleep 0.5
done

fails=0
# Measures until the report has every `key=value` (the step's name first).
expect() {
    local name=$1 i kv ok r=
    shift
    for i in $(seq 1 15); do
        r=$(timeout 60 node "$here/vimium.js" "$mport" http://spectra.test/ "$prefers" || true)
        ok=1
        for kv in "$@" prefers="$prefers"; do
            grep -qF "\"${kv%%=*}\":\"${kv#*=}\"" <<<"$r" || ok=
        done
        if [ -n "$ok" ]; then
            echo "ok   $name ($prefers browser): $r"
            return
        fi
        sleep 1
    done
    echo "FAIL $name ($prefers browser): $r"
    fails=$((fails + 1))
}
# The pages' preferred scheme (Zen's own), light or dark.
prefers=light
# The page around the Vomnibar and the HUD stays as it was, also with the
# Vomnibar closed: a frame whose color-scheme differs from its embedder's is
# painted opaque, over the page below the bar.
clear=(vomnibarOutside=0 closedChanged=0 hudOutside=0)
# Every Vomnibar row, not only the selected one (custom CSS paints the list).
rows=(rows=5 rowTitle='rgb(202, 211, 245)' rowSource='rgb(165, 173, 203)' rowMatch='rgb(198, 160, 246)'
    selectedBg='rgb(66, 79, 114)' selectedUrl='rgb(202, 211, 245)')
yours=(hintBg='rgb(1, 1, 1)' hintText='rgb(2, 2, 2)' frameUrl='moz-extension:' vomnibarBg='rgb(3, 3, 3)' "${clear[@]}"
    rowBg='rgb(4, 4, 4)' rowUrl='rgb(5, 5, 5)' rowTitle='rgb(6, 6, 6)' selectedBg='rgb(9, 9, 9)')
expect "no file: Vimium's look with your CSS" "${yours[@]}"
cp "$here/theme-orange.json" "$state/theme.json"
"${run_env[@]}" "$theming" serve >"$t/serve.log" 2>&1 &
pids+=($!)
for prefers in light dark; do
    expect "serve: Spectra's colours" hintBg='rgb(255, 136, 0)' hintImage=none hintText='rgb(24, 25, 38)' \
        vomnibarBg='rgb(30, 32, 48)' vomnibarText='rgb(202, 211, 245)' inputBg='rgb(54, 58, 79)' "${clear[@]}" \
        "${rows[@]}" rowBg='rgb(30, 32, 48)' lastRowBg='rgb(30, 32, 48)' rowUrl='rgb(255, 136, 0)'
done
sed -e 's/#ff8800/#00aa55/g' -e 's/"mode": "dark"/"mode": "light"/' -e 's/#1e2030/#eff1f5/g' \
    "$state/theme.json" >"$state/theme.json.tmp"
mv "$state/theme.json.tmp" "$state/theme.json"
for prefers in dark light; do
    expect "theme changed live (light)" hintBg='rgb(0, 170, 85)' vomnibarBg='rgb(239, 241, 245)' "${clear[@]}" \
        "${rows[@]}" rowBg='rgb(239, 241, 245)' lastRowBg='rgb(239, 241, 245)' rowUrl='rgb(0, 170, 85)'
done
"${run_env[@]}" "$theming" off >/dev/null
expect "off: yours again" "${yours[@]}"

if [ "$fails" -gt 0 ]; then
    echo "vimium-test: $fails failed; logs:" >&2
    tail -n 20 "$t/serve.log" "$t/zen.log" >&2
    exit 1
fi
echo "vimium-test: all ok"
