# theming's lines in the configs Home Manager writes (btop, kitty, tmux, qutebrowser, fish, nvim, Obsidian, GTK, icons, Vesktop).
{
    config,
    lib,
    options,
    ...
}: let
    cfg = config.programs.spectra;
    th = cfg.theming;
    state = "${config.xdg.stateHome}/spectra/theming";
    on = name: th.enable && lib.elem name th.apps;
    files = import ../files.nix {inherit state;};
    gtkImport = files.gtk.includeLine;
    stylixGtk = lib.attrByPath ["stylix" "targets" "gtk" "enable"] false config;
    obsidianVaults = lib.mapAttrsToList (_: v: v.target) (lib.filterAttrs (_: v: v.enable) (lib.attrByPath ["programs" "obsidian" "vaults"] {} config));
in {
    options.programs.spectra.theming.obsidian.vaults = lib.mkOption {
        type = lib.types.listOf lib.types.str;
        default = obsidianVaults;
        defaultText = lib.literalExpression "the targets of the enabled programs.obsidian.vaults";
        example = ["Obsidian/main" "Obsidian/work"];
        description = ''
            Vaults (relative to your home) that get the snippet: the service
            keeps a copy of theming's file at
            `<vault>/.obsidian/snippets/spectra.css` (`settings.obsidian.vaults`;
            a real file, as Obsidian sees no change through a link). Optional:
            `spectra-theming obsidian add <vault>` does the same at runtime
            (remembered in Spectra's state), so no vault path has to be in
            your config. Both are undone by `off` and a revert. Switch the
            `spectra` snippet on once per vault (Settings → Appearance → CSS
            snippets; Obsidian's own setting, which theming never writes);
            `spectra-theming status` says where it is still off.
        '';
    };

    config = lib.mkMerge [
        (lib.mkIf (on "btop") {
            # A pointer: Stylix sets "stylix"; ours wins, and `off` keeps
            # Stylix's colours in the file until this goes with the next switch.
            programs.btop.settings.color_theme = lib.mkOverride 90 files.btop.path;
        })
        (lib.mkIf (on "kitty" && config.programs.kitty.enable) {
            programs.kitty.extraConfig = lib.mkAfter files.kitty.includeLine;
        })
        (lib.mkIf (on "tmux" && config.programs.tmux.enable) {
            programs.tmux.extraConfig = lib.mkAfter files.tmux.includeLine;
        })
        # After your own colours (Stylix, catppuccin.setup): the hook keeps them to put back.
        (lib.optionalAttrs (options ? programs.qutebrowser.extraConfig) {
            programs.qutebrowser.extraConfig = lib.mkIf (on "qutebrowser" && config.programs.qutebrowser.enable) (lib.mkAfter files.qutebrowser.includeLine);
        })
        # The hook stays in running shells after a switch; it undoes itself
        # at their next prompt once the files are gone.
        (lib.mkIf ((on "fish" || on "starship") && config.programs.fish.enable) {
            programs.fish.interactiveShellInit = lib.mkAfter (builtins.readFile ../../hooks/theming.fish);
        })
        (lib.mkIf (on "nvim" && config.programs.neovim.enable) {
            # initLua is extraLuaConfig's newer name.
            programs.neovim.${
                if options.programs.neovim ? initLua
                then "initLua"
                else "extraLuaConfig"
            } =
                lib.mkAfter (builtins.readFile ../../hooks/nvim.lua);
        })
        # The service copies the snippet in: Obsidian sees no change through a link.
        (lib.mkIf (on "obsidian" && th.obsidian.vaults != []) {
            programs.spectra.theming.settings.obsidian.vaults = lib.mkDefault th.obsidian.vaults;
        })
        # GTK: after your colours in gtk-3.0/ and gtk-4.0/gtk.css. A pointer: the
        # file always exists while this line does (GTK warns on a missing import).
        (lib.optionalAttrs (options ? stylix.targets.gtk.extraCss) {
            stylix.targets.gtk.extraCss = lib.mkIf (on "gtk" && stylixGtk) (lib.mkAfter gtkImport);
        })
        (lib.optionalAttrs (options ? gtk.gtk4.extraCss) {
            gtk.gtk3.extraCss = lib.mkIf (on "gtk" && !stylixGtk) (lib.mkAfter gtkImport);
            gtk.gtk4.extraCss = lib.mkIf (on "gtk" && !stylixGtk) (lib.mkAfter gtkImport);
        })
        # The themed icons before every packaged one; a missing file falls
        # through to the packaged icon. Session-wide: the next login.
        (lib.optionalAttrs (options ? xdg.systemDirs.data) {
            xdg.systemDirs.data = lib.mkIf (on "icons") (lib.mkBefore ["${state}/share"]);
        })
        # The shell prepends it at each start (an import-environment into the user manager can drop it).
        (lib.optionalAttrs (options ? programs.spectra.shell.dataDirs) {
            programs.spectra.shell.dataDirs = lib.mkIf (on "icons") ["${state}/share"];
        })
        (lib.optionalAttrs (options.programs ? nixcord) {
            programs.nixcord.config.enabledThemes = lib.mkIf (on "vesktop") ["spectra.theme.css"];
        })
    ];
}
