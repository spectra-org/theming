#!/usr/bin/env bash
# The Electron loader (electron) in a real, throwaway copy of an
# Electron app (Signal, Element): its app.asar with the loader for <target>
# plus probe.cjs, a temp HOME and state dir, a private Xvfb and bus, and no
# network (its own network namespace, so the app reaches nothing, and the
# X server lives in there too). Steps: no file → the app's own look; a file →
# its colours; changed → the new ones; deleted → the app's own again; the
# whole folder removed and made again → followed; a `spectra-mode` line →
# pages' prefers-color-scheme (dark, then light). With <css> (a rendered
# target file) last: that file, and a screenshot into <shots>.
# Never your app, its profile or your session:
#   env -u WAYLAND_DISPLAY -u DISPLAY -u HYPRLAND_INSTANCE_SIGNATURE \
#     nix develop -c tools/electron-theming-test/run.sh <package> <target> [<css> <shots>]
# <package>: the app's store path (bin/<app> runs electron on share/*/app.asar).
# SPECTRA_PROBE_JS: an expression whose fields join each probe line;
# SPECTRA_PROBE_OWN / SPECTRA_PROBE_WANT: patterns (grep -E) a probe line must
# match without the file and with <css>; SPECTRA_CSS2 / SPECTRA_PROBE_WANT2: a
# second file after it (a mode switch) and its pattern.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
if [ -z "${SPECTRA_IN_NETNS:-}" ]; then
    [ -z "${WAYLAND_DISPLAY:-}${DISPLAY:-}${HYPRLAND_INSTANCE_SIGNATURE:-}" ] || {
        echo "electron-theming-test: unset WAYLAND_DISPLAY, DISPLAY, HYPRLAND_INSTANCE_SIGNATURE" >&2
        exit 1
    }
    # A user and network namespace: no network, and abstract X sockets of its own.
    # Your own uid in there (Electron refuses root), and a runtime dir of its
    # own for the bus's services (the document portal mounts in it).
    rt=$(mktemp -d "${TMPDIR:-/tmp}/et-run.XXXX")
    trap 'rm -r -- "$rt"' EXIT
    SPECTRA_IN_NETNS=1 XDG_RUNTIME_DIR="$rt" unshare --map-current-user -n -- \
        dbus-run-session -- "$0" "$@"
    exit
fi
pkg=${1:?package} target=${2:?target} css=${3:-} shots=${4:-}
theming=${SPECTRA_THEMING:-}
if [ -z "$theming" ]; then
    (cd "$repo" && cargo build -q -p spectra-theming)
    theming="${CARGO_TARGET_DIR:-$repo/target}/debug/spectra-theming"
fi
asar=$(find "$pkg/share" -maxdepth 2 -name app.asar | head -n1)
launcher=$(find "$pkg/bin" -maxdepth 1 \( -type f -o -type l \) | head -n1)
[ -n "$asar" ] && [ -n "$launcher" ] || {
    echo "electron-theming-test: no share/*/app.asar or bin/ in $pkg" >&2
    exit 1
}

t=$(mktemp -d "${TMPDIR:-/tmp}/et.XXXX")
pid= xpid=
cleanup() {
    # The app runs in its own process group (setsid). Its helpers (zygote,
    # renderers) are not our children, so wait until the group is gone before rm.
    if [ -n "$pid" ]; then
        kill -- -"$pid" 2>/dev/null || true
        for _ in $(seq 50); do
            kill -0 -- -"$pid" 2>/dev/null || break
            sleep 0.2
        done
        kill -9 -- -"$pid" 2>/dev/null || true
    fi
    [ -z "$xpid" ] || kill "$xpid" 2>/dev/null || true
    wait 2>/dev/null || true
    if [ -n "${KEEP:-}" ]; then echo "kept $t"; else rm -r -- "$t"; fi
}
trap cleanup EXIT
mkdir -p "$t/home" "$t/config" "$t/cache" "$t/run" "$t/app"
# Element asks which keyring to use when there is none (a private bus): the basic store.
if [ "$target" = element ]; then
    mkdir -p "$t/config/Element"
    echo '{"safeStorageBackend":"basic_text","safeStorageBackendOverride":true}' >"$t/config/Element/electron-config.json"
fi
"$theming" electron "$asar" "$t/app/app.asar" "$target" --also "$here/probe.cjs"
# What the app finds beside its archive (app.asar.unpacked, Element's webapp).
for f in "$(dirname "$asar")"/*; do
    [ "$f" = "$asar" ] || ln -s "$f" "$t/app/"
done
sed "s|$asar|$t/app/app.asar|g" "$(readlink -f "$launcher")" >"$t/launch"
chmod +x "$t/launch"
grep -q "$t/app/app.asar" "$t/launch" || {
    echo "electron-theming-test: $launcher does not name $asar" >&2
    exit 1
}

. "$repo/tools/lib/xvfb.sh"
xvfb_up 1280x800x24 "$t/xvfb.log"
xpid=$XVFB_PID
dir="$t/state/spectra/theming"
file="$dir/$target.css"
probe="$t/probe.jsonl"
env -i HOME="$t/home" PATH="$PATH" LANG=C.UTF-8 DISPLAY="$XVFB_DISPLAY" \
    DBUS_SESSION_BUS_ADDRESS="$DBUS_SESSION_BUS_ADDRESS" XDG_RUNTIME_DIR="$t/run" \
    XDG_STATE_HOME="$t/state" XDG_CONFIG_HOME="$t/config" XDG_CACHE_HOME="$t/cache" \
    ELECTRON_DISABLE_SANDBOX=1 SPECTRA_PROBE="$probe" SPECTRA_PROBE_JS="${SPECTRA_PROBE_JS:-}" \
    setsid "$t/launch" --no-sandbox --disable-gpu --password-store=basic >"$t/app.log" 2>&1 &
pid=$!

# wait_for <what> <grep -E pattern on one page's line> [seconds]
wait_for() {
    local what=$1 pat=$2 n=$((${3:-20} * 10)) i
    for i in $(seq "$n"); do
        if [ -f "$probe" ] && grep -Eq "$pat" "$probe"; then
            echo "ok  $what (~$((i * 100)) ms)"
            return 0
        fi
        sleep 0.1
    done
    echo "FAIL $what; last probe:" >&2
    [ -z "$shots" ] || import -display "$XVFB_DISPLAY" -window root "$shots/$target-fail.png" || true
    cat "$probe" >&2 2>/dev/null || true
    tail -n 20 "$t/app.log" >&2
    exit 1
}
put() {
    mkdir -p "$dir"
    printf '%s\n' "$1" >"$dir/.tmp"
    mv "$dir/.tmp" "$file"
}

wait_for "the app's own look (no file)" '"probe":""' 60
own=$(grep -o '"body":"[^"]*"' "$probe" | head -n1 | sed 's/[()]/\\&/g')
echo "    own: $own"
put ':root{--spectra-probe:a} body{background-color:rgb(1,2,3)!important}'
wait_for "the file's colours" '"body":"rgb\(1, 2, 3\)".*"probe":"a"'
put ':root{--spectra-probe:b} body{background-color:rgb(4,5,6)!important}'
wait_for "changed live" '"body":"rgb\(4, 5, 6\)".*"probe":"b"'
rm "$file"
wait_for "file deleted: own look" "$own.*\"probe\":\"\""
rm -r "$t/state"
sleep 0.5
put ':root{--spectra-probe:c} body{background-color:rgb(7,8,9)!important}'
wait_for "folder removed and made again" '"body":"rgb\(7, 8, 9\)".*"probe":"c"'
# The mode line sets nativeTheme.themeSource: pages' prefers-color-scheme, live.
put '/* spectra-mode: dark */ :root{--spectra-probe:d}'
wait_for "mode dark: pages prefer dark" '"probe":"d","dark":true'
put '/* spectra-mode: light */ :root{--spectra-probe:l}'
wait_for "mode light: pages prefer light" '"probe":"l","dark":false'
if [ -n "$css" ]; then
    rm "$file"
    wait_for "own look again" "$own"
    sleep 2
    [ -z "$shots" ] || import -display "$XVFB_DISPLAY" -window root "$shots/$target-own.png"
    [ -z "${SPECTRA_PROBE_OWN:-}" ] || wait_for "its own colours (probe)" "$SPECTRA_PROBE_OWN"
    cp "$css" "$dir/.tmp" && mv "$dir/.tmp" "$file"
    [ -z "${SPECTRA_PROBE_WANT:-}" ] || wait_for "the target's colours (probe)" "$SPECTRA_PROBE_WANT"
    sleep 2
    echo "    with $css:"
    sed 's/^/    /' "$probe"
    [ -z "$shots" ] || import -display "$XVFB_DISPLAY" -window root "$shots/$target-spectra.png"
    if [ -n "${SPECTRA_CSS2:-}" ]; then
        cp "$SPECTRA_CSS2" "$dir/.tmp" && mv "$dir/.tmp" "$file"
        wait_for "then $SPECTRA_CSS2 (probe)" "$SPECTRA_PROBE_WANT2"
        sleep 1
        [ -z "$shots" ] || import -display "$XVFB_DISPLAY" -window root "$shots/$target-spectra2.png"
    fi
fi
echo "electron-theming-test: $target ok"
