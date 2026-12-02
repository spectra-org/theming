# An Electron app with Spectra's loader in its app.asar (follows theming/<target>.css live); the rest of the package is linked, not rebuilt.
{
    lib,
    callPackage,
    runCommand,
    theming,
}: let
    wd = callPackage ((import ./sources.nix).kit + "/nix/modules/lib/wrap-desktop.nix") {};
in
    target: pkg:
        runCommand "${pkg.pname or (lib.getName pkg)}-spectra-theming" {
            pname = pkg.pname or (lib.getName pkg);
            version = pkg.version or "";
            meta = pkg.meta or {};
            passthru = (pkg.passthru or {}) // {unthemed = pkg;};
        } ''
            ${wd.desktopScript}
            asar=$(find ${pkg}/share -maxdepth 2 -name app.asar | head -n1)
            if [ -z "$asar" ]; then
              echo "spectra-theming: no share/*/app.asar in ${pkg}" >&2
              exit 1
            fi
            cp -rs ${pkg} $out
            chmod -R u+w $out
            rel=''${asar#${pkg}/}
            rm "$out/$rel"
            ${theming}/bin/spectra-theming electron "$asar" "$out/$rel" ${lib.escapeShellArg target}
            # The launchers and desktop entries that name the package run this one.
            for f in $out/bin/* $out/share/applications/*.desktop; do
              [ -L "$f" ] || continue
              src=$(readlink -f "$f")
              grep -q ${pkg} "$src" || continue
              if ! grep -Iq . "$src"; then
                echo "spectra-theming: $src is not text, cannot point it at the new archive" >&2
                exit 1
              fi
              rm "$f"
              case "$f" in
                *.desktop) spectraDesktop "$src" "$f" "" "${pkg}" "$out" ;;
                *) sed "s|${pkg}|$out|g" "$src" > "$f" ;;
              esac
              chmod --reference="$src" "$f"
            done
            grep -rq "$out/$rel" $out/bin || {
              echo "spectra-theming: no launcher in ${pkg}/bin names $asar" >&2
              exit 1
            }
        ''
