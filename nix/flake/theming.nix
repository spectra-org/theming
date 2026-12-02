{
    # The theming service; its home-manager and NixOS modules (with or without
    # the shell's); the headless app tests against the flake-pinned apps: a
    # nixpkgs update that breaks a theme target fails here.
    flake = {
        # The docs site's page of this app (spectra-org.github.io, 147).
        lib.docs.fragments.theming = ../../docs;
        homeManagerModules = rec {
            default = {imports = [../home];};
            spectra-theming = default;
        };
        nixosModules = rec {
            default = {imports = [../nixos];};
            spectra-theming = default;
        };
    };
    perSystem = {
        config,
        pkgs,
        lib,
        ...
    }: let
        ws = config.packages.spectra-workspace;
        theming = config.packages.spectra-theming;
        # Only what the scripts read: a script edit reruns its check, nothing else does.
        tools = lib.fileset.toSource {
            root = ../..;
            fileset = lib.fileset.unions [
                ../../tools/lib
                ../../tools/electron-theming-test
                ../../tools/prism-theming-test
                ../../tools/zen-theming-test/theme-orange.json
            ];
        };
        # A private session bus (the sandbox has no /etc/dbus-1).
        bus = "dbus-run-session --config-file=${pkgs.dbus}/share/dbus-1/session.conf --";
        # The sandbox has no network and no X server; the scripts start their own Xvfb and bus.
        # SPECTRA_IN_NETNS: skip the scripts' own user+network namespace (the sandbox is one).
        appCheck = name: inputs: script:
            pkgs.runCommand "app-${name}" {
                nativeBuildInputs = with pkgs; [bash coreutils findutils gnugrep gnused gawk iproute2 dbus xvfb imagemagick util-linux procps] ++ inputs;
            } ''
                export HOME=$TMPDIR/home XDG_RUNTIME_DIR=$TMPDIR/run SPECTRA_IN_NETNS=1 SPECTRA_THEMING=${theming}/bin/spectra-theming
                mkdir -p $HOME $XDG_RUNTIME_DIR
                cp -r ${tools} src && chmod -R u+w src && cd src
                ${script}
                touch $out
            '';
        electron = target: pkg: appCheck target [] "${bus} bash tools/electron-theming-test/run.sh ${pkg} ${target}";
    in {
        packages.spectra-theming = pkgs.callPackage ../package.nix {inherit (config.packages) spectra-workspace;};
        checks = {
            app-signal = electron "signal" pkgs.signal-desktop;
            app-element = electron "element" pkgs.element-desktop;
            app-teams = electron "teams" pkgs.teams-for-linux;
            # Patched as programs.spectra.theming.prism builds it: also checks the patch still applies.
            app-prism = appCheck "prism" [] "${bus} bash tools/prism-theming-test/run.sh ${import ../prism.nix pkgs.prismlauncher} patched";
            # The fish hook and the zen-web userstyle compile, with the real fish and lessc (skipped without them elsewhere).
            app-theming-hooks = ws.craneLib.cargoTest (ws.commonArgs
                // {
                    pname = "spectra-theming-hooks";
                    src = ../..;
                    CARGO_PROFILE = "";
                    cargoArtifacts = ws.devDeps;
                    cargoExtraArgs = "--locked -p spectra-theming";
                    nativeBuildInputs = [pkgs.fish pkgs.lessc];
                    doInstallCargoArtifacts = false;
                });
        };
    };
}
