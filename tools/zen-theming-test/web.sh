#!/usr/bin/env bash
# The zen-web target end to end in a real, headless Zen with a throwaway
# profile: `spectra-theming serve` (temp config and state) compiles a
# Catppuccin-style userstyle for spectra.test with the pinned Catppuccin lib
# and lessc; the Zen loader registers zen-web.css; a local page (every request
# goes to a local server through the proxy setting, nothing leaves the
# machine) reports what it computes. Steps: no file → the page's own colours;
# serve → Spectra's (also over the page's own rules; other.test untouched);
# theme.json changed → the new ones; `spectra-theming off` → the page's own.
# Never your Zen, its profiles or your session:
#   env -u WAYLAND_DISPLAY -u DISPLAY -u HYPRLAND_INSTANCE_SIGNATURE \
#     nix develop -c dbus-run-session -- tools/zen-theming-test/web.sh [zen package] [userstyles]
# The package as in run.sh; userstyles defaults to the pinned
# nix/userstyles.nix (fetched once into the store).
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
[ -n "${DBUS_SESSION_BUS_ADDRESS:-}" ] || {
    echo "zen-web-test: run under dbus-run-session" >&2
    exit 1
}
[ -z "${WAYLAND_DISPLAY:-}${DISPLAY:-}${HYPRLAND_INSTANCE_SIGNATURE:-}" ] || {
    echo "zen-web-test: unset WAYLAND_DISPLAY, DISPLAY, HYPRLAND_INSTANCE_SIGNATURE" >&2
    exit 1
}
command -v lessc >/dev/null || {
    echo "zen-web-test: no lessc (run in the dev shell)" >&2
    exit 1
}
pkg=${1:-}
if [ -z "$pkg" ]; then
    bin=$(command -v zen-beta || command -v zen || true)
    [ -n "$bin" ] || {
        echo "zen-web-test: no zen-beta or zen on PATH; pass the package" >&2
        exit 1
    }
    pkg=$(dirname "$(dirname "$(readlink -f "$bin")")")
fi
userstyles=${2:-}
if [ -z "$userstyles" ]; then
    rev=$(sed -n 's/.*rev = "\(.*\)";/\1/p' "$repo/apps/theming/nix/userstyles.nix")
    userstyles=$(nix flake prefetch --json "github:catppuccin/userstyles/$rev" |
        node -e 'process.stdout.write(JSON.parse(require("fs").readFileSync(0)).storePath)')
fi
launcher=$(find "$pkg/bin" -maxdepth 1 -type f -name 'zen*' | head -n1)
wrapped=$(grep -o "\"$pkg/bin/\.[^\"]*-wrapped\"" "$launcher" | tr -d '"')
gre=$(dirname "$(readlink -f "$wrapped")")

t=$(mktemp -d "${TMPDIR:-/tmp}/zw.XXXX")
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
mkdir -p "$t/home" "$state" "$t/profile" "$t/u/styles"
# The pinned lib, the test style in place of a real site's.
ln -s "$userstyles/lib" "$t/u/lib"
cp -r "$repo/apps/theming/crates/theming-service/src/web/testdata/spectra-test" "$t/u/styles/"
# Under the name "proton" it gets the mail-body rules, for its own sites (spectra.test).
cp -r "$t/u/styles/spectra-test" "$t/u/styles/proton"
cat >"$t/theming.toml" <<EOF
[targets.zen-web]
[web]
styles = ["spectra-test", "proton"]
userstyles = "$t/u"
EOF

cp -rs "$gre" "$t/gre"
chmod -R u+w "$t/gre"
for f in zen zen-bin; do cp --remove-destination "$gre/$f" "$t/gre/$f"; done
install -D -m 644 "$repo/apps/theming/zen/autoconfig.js" "$t/gre/defaults/pref/spectra-theming.js"
# A Zen built with the loader links its own copy here.
rm -f "$t/gre/spectra-theming.cfg"
sed -e "s|@file@|$state/theming/zen.css|" -e "s|@web@|$state/theming/zen-web.css|" \
    "$repo/apps/theming/zen/loader.js" >"$t/gre/spectra-theming.cfg"
sed "s|\"$wrapped\"|\"$t/gre/zen\"|" "$launcher" >"$t/zen"
chmod +x "$t/zen"
port=${PORT:-18573}
node "$here/server.js" "$port" "$t/report" &
pids+=($!)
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
user_pref("dom.security.https_only_mode", false);
EOF
run_env=(env -i HOME="$t/home" PATH="$PATH" LANG="${LANG:-C.UTF-8}"
    XDG_CONFIG_HOME="$t/home/.config" XDG_CACHE_HOME="$t/home/.cache"
    XDG_STATE_HOME="$t/state" XDG_RUNTIME_DIR="$t/home" SPECTRA_THEMING_CONFIG="$t/theming.toml"
    DBUS_SESSION_BUS_ADDRESS="$DBUS_SESSION_BUS_ADDRESS")
"${run_env[@]}" MOZ_HEADLESS=1 "$t/zen" --headless --no-remote --profile "$t/profile" \
    http://spectra.test/ http://other.test/ http://mail.spectra.test/ >"$t/zen.log" 2>&1 &
pids+=($!)

fails=0
# Waits until the host's report has every `key=value` (the step's name first).
expect() {
    local name=$1 host=$2 i kv ok
    shift 2
    for i in $(seq 1 60); do
        ok=1
        for kv in "$@"; do
            grep -qF "\"${kv%%=*}\":\"${kv#*=}\"" "$t/report.$host" 2>/dev/null || ok=
        done
        if [ -n "$ok" ]; then
            echo "ok   $name: $(cat "$t/report.$host")"
            return
        fi
        sleep 0.5
    done
    echo "FAIL $name: $(cat "$t/report.$host" 2>/dev/null || echo 'no report')"
    fails=$((fails + 1))
}
own=(bodyBg='rgb(255, 255, 255)' accent= link='rgb(0, 0, 238)' filter=none)
# The mail as sent: a light iframe, no filter.
sent=(frameUrl='http://mail.spectra.test/' frameScheme=light mailBg='rgba(0, 0, 0, 0)' rootFilter=none imgFilter=none)
expect "mail as sent" mail.spectra.test "${sent[@]}"

expect "no file: the page's own" spectra.test "${own[@]}"
cp "$here/theme-orange.json" "$state/theme.json"
"${run_env[@]}" "$theming" serve >"$t/serve.log" 2>&1 &
pids+=($!)
expect "serve: Spectra's colours" spectra.test bodyBg='rgb(1, 2, 3)' accent='#ff8800' \
    link='rgb(204, 109, 0)' filter=flood
expect "another site untouched" other.test "${own[@]}"
expect "mail body in Spectra's colours (filter)" mail.spectra.test frameScheme=dark \
    mailBg='rgb(1, 2, 3)' rootFilter=palette imgFilter='invert(1) hue-rotate(180deg)' whiteEdge=no readable=yes
sed 's/#ff8800/#00aa55/g' "$state/theme.json" >"$state/theme.json.tmp"
mv "$state/theme.json.tmp" "$state/theme.json"
expect "theme changed live" spectra.test bodyBg='rgb(1, 2, 3)' accent='#00aa55'
"${run_env[@]}" "$theming" off >/dev/null
expect "off: the page's own again" spectra.test "${own[@]}"
expect "off: the mail as sent" mail.spectra.test "${sent[@]}"

if [ "$fails" -gt 0 ]; then
    echo "zen-web-test: $fails failed; logs:" >&2
    tail -n 20 "$t/serve.log" "$t/zen.log" >&2
    exit 1
fi
echo "zen-web-test: all ok"
