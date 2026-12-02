# programs.spectra.theming: the loaders and patches that go into other apps'
# packages (Zen, Signal, Element, Teams, Prism); each returns the package unchanged
# while its target is off.
{
    config,
    lib,
    pkgs,
    options,
    ...
}: let
    th = config.programs.spectra.theming;
    on = name: th.enable && lib.elem name th.apps;
    state = "${config.xdg.stateHome}/spectra/theming";
    # Zen runs autoconfig from the folder of its real binary (the unwrapped
    # package), so the loader goes there; the wrapper's extraPrefs never run.
    zenLoader = pkgs.writeText "spectra-theming.cfg" (
        builtins.replaceStrings ["@file@" "@web@" "@vimium@"] ["${state}/zen.css" "${state}/zen-web.css" "${state}/vimium.css"] (builtins.readFile ../../zen/loader.js)
    );
    withZenLoader = pkg:
        if !(on "zen" || on "zen-web" || on "vimium")
        then pkg
        else
            pkg.overrideAttrs (old: {
                postInstall =
                    (old.postInstall or "")
                    + ''
                        for libdir in "$out"/lib/zen-bin-*; do
                          chmod u+w "$libdir"
                          install -m 644 ${zenLoader} "$libdir/spectra-theming.cfg"
                          chmod -R u+w "$libdir/defaults"
                          install -D -m 644 ${../../zen/autoconfig.js} "$libdir/defaults/pref/spectra-theming.js"
                        done
                    '';
            });
    withElectron = target: pkg:
        if on target
        then pkgs.callPackage ../electron.nix {theming = th.package;} target pkg
        else pkg;
    withPrism = pkg:
        if on "prism"
        then import ../prism.nix pkg
        else pkg;
    # The one list of loaders, by target name: the per-target `withLoader`
    # options and `wrap` both read it.
    loaders = {
        zen = withZenLoader;
        signal = withElectron "signal";
        element = withElectron "element";
        teams = withElectron "teams";
        prism = withPrism;
    };
in {
    options.programs.spectra.theming = {
        wrap = lib.mkOption {
            type = lib.types.functionTo (lib.types.functionTo lib.types.package);
            readOnly = true;
            default = target: pkg: (loaders.${target} or lib.id) pkg;
            defaultText = lib.literalMD "`target: pkg:` the target's loader applied to `pkg`";
            description = ''
                `wrap "<target>" pkg`: the loader of that target (`zen`,
                `signal`, `element`, `teams`, `prism`) applied to `pkg` while
                the target is in `apps`; `pkg` unchanged when it is off, when
                the target has no loader, and for an unknown name. For
                consumers that look loaders up by target name, e.g.
                `theming.wrap "signal" pkgs.signal-desktop`.
            '';
        };
        zen.withLoader = lib.mkOption {
            type = lib.types.functionTo lib.types.package;
            readOnly = true;
            default = loaders.zen;
            defaultText = lib.literalMD "a function adding the loader to an unwrapped Zen";
            description = ''
                Adds Spectra's Zen loader to an unwrapped Zen package (it
                follows `zen.css`, `zen-web.css` and `vimium.css` live and drops each
                when its file is gone); returns the package unchanged while none of
                `zen`, `zen-web` and `vimium` is in `apps`, so
                turning theming off removes the loader with the next switch.
                Use it for zen-browser-flake's `programs.zen-browser.unwrappedPackage`
                (not with its Sine mods: both claim Zen's autoconfig). See
                README.md.
            '';
        };
        signal.withLoader = lib.mkOption {
            type = lib.types.functionTo lib.types.package;
            readOnly = true;
            default = loaders.signal;
            defaultText = lib.literalMD "a function adding the Electron loader to a Signal Desktop package";
            description = ''
                Adds Spectra's Electron loader to a Signal Desktop package (your
                own build too, e.g. one with a Catppuccin patch): Signal then
                follows `signal.css` live and shows its own look without it.
                The package is linked, only its app.asar is new (no rebuild).
                Returns the package unchanged while `signal` is not in `apps`,
                so turning theming off removes the loader with the next switch.
            '';
        };
        element.withLoader = lib.mkOption {
            type = lib.types.functionTo lib.types.package;
            readOnly = true;
            default = loaders.element;
            defaultText = lib.literalMD "a function adding the Electron loader to an Element Desktop package";
            description = ''
                As `signal.withLoader`, for Element Desktop (`element.css`).
                Set for `programs.element-desktop` already; for an Element
                installed another way.
            '';
        };
        teams.withLoader = lib.mkOption {
            type = lib.types.functionTo lib.types.package;
            readOnly = true;
            default = loaders.teams;
            defaultText = lib.literalMD "a function adding the Electron loader to a teams-for-linux package";
            description = ''
                As `signal.withLoader`, for teams-for-linux (`teams.css`: only
                Spectra's light/dark; Electron reads no settings portal, so this
                is the live route). Teams follows it with teams-for-linux's
                `appearance.followSystemTheme = true` in its config.json.
            '';
        };
        prism.withLoader = lib.mkOption {
            type = lib.types.functionTo lib.types.package;
            readOnly = true;
            default = loaders.prism;
            defaultText = lib.literalMD "a function patching Prism Launcher to re-read its current theme";
            description = ''
                Prism Launcher with a small patch (prism): when the
                current theme's folder changes, Prism reads it again and applies
                it, so Spectra's theme follows live. Rebuilds Prism from source.
                Without it the `Spectra` theme applies at Prism's start (or when
                picked again). Returns the package unchanged while `prism` is not
                in `apps`.
            '';
        };
    };

    config = lib.mkMerge [
        (lib.optionalAttrs (options ? programs.element-desktop.package) {
            programs.element-desktop.package = lib.mkIf (on "element") (lib.mkDefault (withElectron "element" pkgs.element-desktop));
        })
        # Element's light/dark base follows the portal's color-scheme, under the loader's colours.
        (lib.optionalAttrs (options ? programs.element-desktop.settings) {
            programs.element-desktop.settings.setting_defaults.use_system_theme = lib.mkIf (on "element") (lib.mkDefault true);
        })
    ];
}
