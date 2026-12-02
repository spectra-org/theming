#!/usr/bin/env bash
# The prism target end to end with a real, throwaway Prism Launcher: a temp
# HOME whose prismlauncher.cfg picks the `Spectra` theme, `spectra-theming
# serve` following a temp theme.json, a private Xvfb and bus, no network.
# Steps: serve copies the theme into Prism's themes folder; Prism starts on
# it; theme.json changes → the copy changes → Prism repaints (with the
# live-themes patch; without it Prism keeps the colours it started with);
# `off` → the Stylix fallback in the copy; `revert` → nothing left of it.
# Never your Prism, its data or your session:
#   env -u WAYLAND_DISPLAY -u DISPLAY -u HYPRLAND_INSTANCE_SIGNATURE \
#     nix develop -c tools/prism-theming-test/run.sh <prismlauncher package> [patched|plain] [<shots dir>]
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
if [ -z "${SPECTRA_IN_NETNS:-}" ]; then
    [ -z "${WAYLAND_DISPLAY:-}${DISPLAY:-}${HYPRLAND_INSTANCE_SIGNATURE:-}" ] || {
        echo "prism-theming-test: unset WAYLAND_DISPLAY, DISPLAY, HYPRLAND_INSTANCE_SIGNATURE" >&2
        exit 1
    }
    rt=$(mktemp -d "${TMPDIR:-/tmp}/pt-run.XXXX")
    trap 'rm -r -- "$rt"' EXIT
    SPECTRA_IN_NETNS=1 XDG_RUNTIME_DIR="$rt" unshare --map-current-user -n -- \
        dbus-run-session -- "$0" "$@"
    exit
fi
pkg=${1:?prismlauncher package} kind=${2:-patched} shots=${3:-}
theming=${SPECTRA_THEMING:-}
if [ -z "$theming" ]; then
    (cd "$repo" && cargo build -q -p spectra-theming)
    theming="${CARGO_TARGET_DIR:-$repo/target}/debug/spectra-theming"
fi

t=$(mktemp -d "${TMPDIR:-/tmp}/pt.XXXX")
pid= spid= xpid=
cleanup() {
    for p in $pid $spid $xpid; do kill "$p" 2>/dev/null || true; done
    wait 2>/dev/null || true
    if [ -n "${KEEP:-}" ]; then echo "kept $t"; else rm -r -- "$t"; fi
}
trap cleanup EXIT
export HOME="$t/home" XDG_STATE_HOME="$t/state" XDG_CONFIG_HOME="$t/config" XDG_DATA_HOME="$t/data" XDG_CACHE_HOME="$t/cache"
data="$XDG_DATA_HOME/PrismLauncher"
copy="$data/themes/Spectra/theme.json"
mkdir -p "$HOME" "$data/themes" "$XDG_CONFIG_HOME/spectra" "$t/fallback/prism"
printf 'ApplicationTheme=Spectra\nIconTheme=pe_light\nLanguage=en_US\nAnalytics=false\nAnalyticsSeen=2\n' >"$data/prismlauncher.cfg"
# Two themes: the orange test theme and the same with another background.
cp "$repo/tools/zen-theming-test/theme-orange.json" "$t/a.json"
sed 's/#010203/#203040/g' "$t/a.json" >"$t/b.json"
"$theming" render --theme "$t/b.json" --out "$t/fallback" prism
sed -i 's/#203040/#405060/g' "$t/fallback/prism/theme.json"
cp "$t/a.json" "$t/theme.json"
printf 'theme = "%s"\nfallback = "%s"\n[targets.prism]\n' "$t/theme.json" "$t/fallback" >"$XDG_CONFIG_HOME/spectra/theming.toml"

"$theming" serve >"$t/serve.log" 2>&1 &
spid=$!
for _ in $(seq 50); do
    [ -f "$copy" ] && break
    sleep 0.1
done
grep -q '"Window": "#010203"' "$copy" || {
    echo "FAIL serve did not copy the theme" >&2
    cat "$t/serve.log" >&2
    exit 1
}
echo "ok  serve copied the theme into Prism's themes folder"

. "$repo/tools/lib/xvfb.sh"
xvfb_up 1280x800x24 "$t/xvfb.log"
xpid=$XVFB_PID
DISPLAY=$XVFB_DISPLAY QT_QPA_PLATFORM=xcb "$pkg/bin/prismlauncher" >"$t/prism.log" 2>&1 &
pid=$!

# shows <rgb hex>: the colour fills a good part of the screen.
shows() {
    local hex=$1 n
    import -display "$XVFB_DISPLAY" -window root "$t/shot.png"
    n=$(convert "$t/shot.png" -format %c histogram:info:- | grep -i "#$hex" | awk '{print $1+0}' | head -n1)
    [ "${n:-0}" -gt 20000 ]
}
wait_shows() {
    local what=$1 hex=$2 secs=${3:-20} i
    for i in $(seq $((secs * 2))); do
        if shows "$hex"; then
            echo "ok  $what (#$hex, ~$((i * 500)) ms)"
            [ -z "$shots" ] || cp "$t/shot.png" "$shots/prism-$kind-$hex.png"
            return 0
        fi
        sleep 0.5
    done
    echo "FAIL $what: no #$hex on screen" >&2
    [ -z "$shots" ] || cp "$t/shot.png" "$shots/prism-$kind-fail.png"
    tail -n 20 "$t/prism.log" >&2
    return 1
}
wait_shows "Prism starts on Spectra's theme" 010203 60
cp "$t/b.json" "$t/theme.json.tmp" && mv "$t/theme.json.tmp" "$t/theme.json"
for _ in $(seq 50); do
    grep -q '#203040' "$copy" && break
    sleep 0.1
done
if [ "$kind" = patched ]; then
    wait_shows "a theme change repaints Prism live" 203040
    grep -q 'Theme files changed, reloading "Spectra"' "$t/prism.log" ||
        grep -q 'Theme files changed' "$t/prism.log"
    "$theming" off >/dev/null
    grep -q '#405060' "$copy" || {
        echo "FAIL off: the copy does not hold the fallback" >&2
        exit 1
    }
    wait_shows "off: Prism on the fallback, live" 405060
else
    sleep 5
    if shows 203040; then
        echo "FAIL an unpatched Prism repainted" >&2
        exit 1
    fi
    echo "ok  unpatched Prism keeps its start colours (no live reload)"
    "$theming" off >/dev/null
fi
kill "$pid"
wait "$pid" 2>/dev/null || true
pid=
kill "$spid"
wait "$spid" 2>/dev/null || true
spid=
"$theming" revert
if [ -e "$data/themes/Spectra" ] || [ -e "$XDG_STATE_HOME/spectra/theming" ]; then
    echo "FAIL revert left files:" >&2
    find "$data/themes/Spectra" "$XDG_STATE_HOME/spectra/theming" >&2 2>/dev/null || true
    exit 1
fi
echo "ok  revert: Spectra's theme folder (and Prism's resources in it) gone"
echo "prism-theming-test: $kind ok"
