#!/usr/bin/env bash
# The Zen loader in a real, headless Zen with a throwaway profile. The program
# folder is a copy of your installed Zen's unwrapped one (links, the binaries
# copied as wrapFirefox does) with what `programs.spectra.theming.zen.withLoader`
# adds: zen/autoconfig.js and the loader (plus probe.js, which
# reports computed styles, and contrast.js + audit.js, the contrast audits).
# The profile has this folder's userChrome.css and userContent.css: Stylix's,
# your own rules on var(--spectra-…, <Stylix>).
# Steps: no file → Stylix; Spectra's rendered zen.css → its colours (also over
# Zen's inline workspace colour, in about:preferences and about:addons, their
# nav items and buttons too); changed → the new ones; deleted → Stylix again;
# then text contrast (WCAG) of settings, add-ons, menus, panels and the library with a light
# and a dark zen.css over Zen's dark and light scheme.
# Never your Zen, its profiles or your session (it runs in tools/sandbox):
#   [ZEN_TEST_SHOTS=<dir>] nix develop -c tools/zen-theming-test/run.sh [zen package]
# The package (wrapped) defaults to the one `zen-beta` (or `zen`) on PATH resolves to.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
pkg=${1:-}
if [ -z "$pkg" ]; then
    bin=$(command -v zen-beta || command -v zen || true)
    [ -n "$bin" ] || {
        echo "zen-theming-test: no zen-beta or zen on PATH; pass the package" >&2
        exit 1
    }
    pkg=$(dirname "$(dirname "$(readlink -f "$bin")")")
fi
. "$repo/tools/lib/sandbox.sh"
sandbox_reexec "$0" "$pkg"
launcher=$(find "$pkg/bin" -maxdepth 1 -type f -name 'zen*' | head -n1)
wrapped=$(grep -o "\"$pkg/bin/\.[^\"]*-wrapped\"" "$launcher" | tr -d '"')
[ -n "$launcher" ] && [ -n "$wrapped" ] || {
    echo "zen-theming-test: $pkg is not a wrapped Zen" >&2
    exit 1
}
# The folder of the real binary: where Zen reads autoconfig from.
gre=$(dirname "$(readlink -f "$wrapped")")

t=$(mktemp -d "${TMPDIR:-/tmp}/zt.XXXX")
pid=
cleanup() {
    [ -z "$pid" ] || kill "$pid" 2>/dev/null || true
    wait 2>/dev/null || true
    rm -r -- "$t"
}
trap cleanup EXIT
mkdir -p "$t/home" "$t/state/spectra/theming" "$t/profile/chrome"
(cd "$repo" && cargo run -q -p spectra-theming -- render --theme "$here/theme-orange.json" --out "$t/render" zen)
cp -rs "$gre" "$t/gre"
chmod -R u+w "$t/gre"
for f in zen zen-bin; do cp --remove-destination "$gre/$f" "$t/gre/$f"; done
css="$t/state/spectra/theming/zen.css"
install -D -m 644 "$repo/zen/autoconfig.js" "$t/gre/defaults/pref/spectra-theming.js"
# A Zen built with the loader links its own copy here.
rm -f "$t/gre/spectra-theming.cfg"
{
    sed "s|@file@|$css|" "$repo/zen/loader.js"
    sed "s|@out@|$t/probe.json|" "$here/probe.js"
    cat "$here/contrast.js"
    sed "s|@dir@|$t|" "$here/audit.js"
} >"$t/gre/spectra-theming.cfg"
sed "s|\"$wrapped\"|\"$t/gre/zen\"|" "$launcher" >"$t/zen"
chmod +x "$t/zen"
cp "$here/userChrome.css" "$here/userContent.css" "$t/profile/chrome/"
# No network: every request goes to a closed local port.
cat >"$t/profile/user.js" <<'EOF'
user_pref("toolkit.legacyUserProfileCustomizations.stylesheets", true);
user_pref("browser.shell.checkDefaultBrowser", false);
user_pref("datareporting.policy.dataSubmissionEnabled", false);
user_pref("app.update.enabled", false);
user_pref("network.proxy.type", 1);
user_pref("network.proxy.http", "127.0.0.1");
user_pref("network.proxy.http_port", 9);
user_pref("network.proxy.ssl", "127.0.0.1");
user_pref("network.proxy.ssl_port", 9);
user_pref("network.proxy.allow_hijacking_localhost", true);
EOF

env -i HOME="$t/home" PATH="$PATH" LANG="${LANG:-C.UTF-8}" \
    XDG_CONFIG_HOME="$t/home/.config" XDG_CACHE_HOME="$t/home/.cache" \
    XDG_STATE_HOME="$t/state" XDG_RUNTIME_DIR="$t/home" \
    DBUS_SESSION_BUS_ADDRESS="$DBUS_SESSION_BUS_ADDRESS" MOZ_HEADLESS=1 \
    MOZ_HEADLESS_WIDTH=1400 MOZ_HEADLESS_HEIGHT=1000 \
    "$t/zen" --headless --no-remote --profile "$t/profile" about:blank >"$t/zen.log" 2>&1 &
pid=$!

# Waits until probe.json has every `key=value` (the step's name first).
fails=0
expect() {
    local name=$1 i kv ok
    shift
    for i in $(seq 1 60); do
        ok=1
        for kv in "$@"; do
            grep -qF "\"${kv%%=*}\":\"${kv#*=}\"" "$t/probe.json" 2>/dev/null || ok=
        done
        if [ -n "$ok" ]; then
            echo "ok   $name: $(cat "$t/probe.json")"
            return
        fi
        sleep 0.5
    done
    echo "FAIL $name: $(cat "$t/probe.json" 2>/dev/null || echo 'no probe output')"
    fails=$((fails + 1))
}
# Stylix Catppuccin Macchiato; the inline colour is what Zen's workspace code wrote.
stylix=(spectraBase0D= sheets=0 zenPrimary='#8aadf4' zenColorsPrimary='#494d64'
    urlbar='rgb(73, 77, 100)' inlinePrimary='#123456' prefsSpectra= prefsBg='rgb(36, 39, 58)'
    prefsAccent='#8aadf4' prefsNavBg='rgb(73, 77, 100)' addonsZenPrimary=AccentColor)

expect "no file: Stylix" "${stylix[@]}" prefsUrl=about:preferences
cp "$t/render/zen.css" "$css"
expect "Spectra's zen.css" spectraBase0D='#ff8800' sheets=1 zenPrimary='#ff8800' \
    zenColorsPrimary='#112233' urlbar='rgb(17, 34, 51)' inlinePrimary='#123456' \
    prefsSpectra='#ff8800' prefsBg='rgb(1, 2, 3)' prefsAccent='#ff8800' \
    prefsNavBg='rgba(0, 0, 0, 0)' prefsNavSelBg='rgb(66, 79, 114)' prefsNavSelColor='rgb(202, 211, 245)' \
    prefsButtonBg='rgb(17, 34, 51)' addonsBg='rgb(1, 2, 3)' addonsZenPrimary='#ff8800' \
    addonsNavSelBg='rgb(66, 79, 114)' addonsNavSelColor='rgb(202, 211, 245)'
expect "dark: chrome contrast" ctrGlance=ok ctrIcons=ok ctrEssentials=ok ctrWorkspaces=ok
sed 's/#ff8800/#00aa55/g' "$css" >"$css.tmp"
mv "$css.tmp" "$css"
expect "changed live" spectraBase0D='#00aa55' sheets=1 zenPrimary='#00aa55' \
    prefsSpectra='#00aa55' prefsAccent='#00aa55'
rm "$css"
expect "deleted: Stylix again" "${stylix[@]}"
# Light Spectra over Zen's own (dark) scheme: no white on white.
(cd "$repo" && cargo run -q -p spectra-theming -- render --theme "$here/theme-light.json" --out "$t/render-light" zen)
cp "$t/render-light/zen.css" "$css"
expect "light: chrome contrast" spectraBase0D='#1e66f5' ctrGlance=ok ctrIcons=ok ctrEssentials=ok ctrWorkspaces=ok

# Contrast audits (audit.js): every visible text and icon of the settings and
# add-ons pages and of the menus and panels, light and dark Spectra over Zen's
# dark (your setting) and light scheme. Screenshots: ZEN_TEST_SHOTS=<dir>.
audit() {
    local label=$1 scheme=$2 i
    printf '{"label":"%s","scheme":%s}' "$label" "$scheme" >"$t/audit-req.json.tmp"
    mv "$t/audit-req.json.tmp" "$t/audit-req.json"
    for i in $(seq 1 240); do
        [ -s "$t/audit-$label.json" ] && break
        sleep 0.5
    done
    if grep -q '"ok": true' "$t/audit-$label.json" 2>/dev/null; then
        echo "ok   contrast $label: $(grep -o '"checked": [0-9]*' "$t/audit-$label.json")"
    else
        echo "FAIL contrast $label: $(head -c 6000 "$t/audit-$label.json" 2>/dev/null || echo 'no audit output')"
        fails=$((fails + 1))
    fi
}
# A light scheme from a wallpaper (Material roles), as Spectra makes them.
(cd "$repo" && cargo run -q -p spectra-theming -- render --theme "$here/theme-wallpaper-light.json" --out "$t/render-wall" zen)
cp "$t/render-wall/zen.css" "$css"
expect "light from a wallpaper" spectraBase0D='#136682' ctrGlance=ok
audit light-on-dark-zen 0
audit light-on-light-zen 1
cp "$t/render/zen.css" "$css"
expect "dark again" spectraBase0D='#ff8800'
audit dark-on-dark-zen 0
audit dark-on-light-zen 1
rm "$css"
if [ -n "${ZEN_TEST_SHOTS:-}" ]; then
    mkdir -p "$ZEN_TEST_SHOTS"
    cp "$t"/shots/* "$t"/audit-*.json "$ZEN_TEST_SHOTS/"
fi

kill "$pid" 2>/dev/null || true
if [ "$fails" -gt 0 ]; then
    echo "zen-theming-test: $fails failed; log:" >&2
    tail -n 40 "$t/zen.log" >&2
    exit 1
fi
echo "zen-theming-test: all ok"
