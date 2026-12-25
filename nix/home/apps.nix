# programs.spectra.theming.apps: the targets, the service that runs them, the revert when theming goes.
{
    config,
    lib,
    pkgs,
    ...
}: let
    cfg = config.programs.spectra;
    th = cfg.theming;
    state = "${config.xdg.stateHome}/spectra/theming";
    on = name: th.enable && lib.elem name th.apps;
    anySpectra = lib.any (n: (cfg.${n}.enable or false)) ["music" "calendar" "home" "vault"] || (cfg.shell.enable or false);
in {
    options.programs.spectra.theming.apps = lib.mkOption {
        type = lib.types.listOf (lib.types.enum ["kitty" "btop" "tmux" "hyprland" "vesktop" "fish" "nvim" "starship" "obsidian" "gtk" "zen" "zen-web" "vimium" "signal" "element" "teams" "prism" "qutebrowser" "icons" "palette" "dconf" "kvantum" "cursor"]);
        default = [];
        example = ["kitty" "btop" "tmux" "hyprland" "vesktop" "fish" "nvim" "starship" "zen"];
        description = ''
            The built-in targets to run (each becomes `settings.targets.<name>`).
            Home Manager adds what it can reach: btop's `color_theme`, the
            kitty/tmux includes when `programs.kitty`/`programs.tmux` are used,
            Vesktop's `enabledThemes` (nixcord), the fish
            prompt hook (fish and starship) when `programs.fish` is used,
            starship's template from `programs.starship.settings`, the nvim
            loader when `programs.neovim` is used, the Obsidian vaults
            (`obsidian.vaults`), the gtk.css `@import` (Stylix's gtk target,
            else Home Manager's gtk), and for `zen-web` the pinned
            Catppuccin userstyles and lessc (`settings.web`), Element's
            loader (`programs.element-desktop`), the qutebrowser hook at the end
            of config.py (`programs.qutebrowser`). Signal needs its package
            through `signal.withLoader`; Prism its theme picked (and, for
            live changes, `prism.withLoader`). Hyprland needs
            no line (runtime; `hyprland.inConfig`). `icons`: Spectra's app
            icons in the theme's colours, an icon theme in theming's `share`,
            which Home Manager puts first in `XDG_DATA_DIRS` (`xdg.systemDirs.data`;
            next login; other launchers pick up new colours at their restart,
            Spectra's own at once). `palette`: the live base16 colours as
            `palette.yaml` and `palette.json` for other tools (`files.palette.path`).
            `dconf` (experimental): writes `color-scheme` and, with
            `settings.icons.variants` (default: Stylix's
            `icons.light`/`icons.dark`), `icon-theme` at each light/dark
            switch; your values come back with `off` and when theming is
            turned off. `kvantum` (experimental): a Kvantum theme
            `Spectra` from the live colours in `~/.config/Kvantum/Spectra`,
            named in kvantum.kvconfig (`qt.kvantum`); Qt apps take it at
            their start (Kvantum never re-reads). Other configs: one line
            each, in `files.<target>.includeLine`. `cursor` (experimental):
            Stylix's cursor theme (`settings.cursor.source`, needs SVG
            cursors: catppuccin-cursors) in the live colours, applied at once
            (`hyprctl setcursor`, dconf's `cursor-theme`; X11 apps at their
            restart); `XCURSOR_THEME` and `HYPRCURSOR_THEME` name it (next
            login). Drop your own `hyprctl setcursor` at Hyprland's start.
        '';
    };

    config = lib.mkMerge [
        (lib.mkIf th.enable {
            programs.spectra.theming.settings.targets = lib.genAttrs th.apps (_: lib.mkDefault {});
            systemd.user.services.spectra-theming = {
                Unit = {
                    Description = "Spectra theming (other apps follow Spectra's colours)";
                    After = ["graphical-session.target"];
                    PartOf = ["graphical-session.target"];
                };
                Service = {
                    Type = "exec";
                    ExecStart = "${th.package}/bin/spectra-theming serve";
                    Restart = "on-failure";
                    RestartSec = "5s";
                };
                Install.WantedBy = ["graphical-session.target"];
            };
        })
        (lib.mkIf (on "zen-web") {
            programs.spectra.theming.settings.web = {
                userstyles = lib.mkDefault "${pkgs.callPackage ../userstyles.nix {}}";
                lessc = lib.mkDefault "${pkgs.lessc}/bin/lessc";
            };
            warnings = lib.optional ((th.settings.web.styles or null) == null || th.settings.web.styles == []) "programs.spectra.theming: zen-web is on but settings.web.styles is empty, so no site is styled.";
        })
        # Turned off (or never on) while Spectra stays: whatever theming left
        # goes, after Home Manager linked the configs that no longer name it.
        (lib.mkIf (!th.enable && anySpectra) {
            home.activation.spectraThemingRevert = config.lib.dag.entryAfter ["linkGeneration"] ''
                if [ -e ${lib.escapeShellArg state} ]; then
                  run ${th.package}/bin/spectra-theming revert
                fi
            '';
        })
    ];
}
