# programs.spectra.theming: terminal apps on the terminal's palette, so
# kitty's live palette recolours them (nothing rendered or reloaded for them).
{
    config,
    lib,
    pkgs,
    options,
    ...
}: let
    th = config.programs.spectra.theming;
    on = name: th.enable && lib.elem name th.apps;
    term = name: th.enable && lib.elem name th.terminalApps && lib.attrByPath ["programs" name "enable"] false config;
    # Stylix's target gives the app hex colours; your own setting wins.
    stylixOff = name:
        lib.optionalAttrs (lib.hasAttrByPath ["stylix" "targets" name "enable"] options) {
            stylix.targets.${name}.enable = lib.mkIf (term name) (lib.mkDefault false);
        };
    # bat's base16 theme for terminals with the 16-21 extras (as the kitty target sets them).
    base16Tm = "${pkgs.bat.src}/assets/themes/base16-256.tmTheme";
in {
    options.programs.spectra.theming.terminalApps = lib.mkOption {
        type = lib.types.listOf (lib.types.enum ["yazi" "bat" "delta" "fzf" "atuin" "lsd"]);
        default = ["yazi" "bat" "delta" "fzf" "atuin" "lsd"];
        description = ''
            Terminal apps put on the terminal's palette while theming is on,
            so kitty's live palette recolours them (no file, no reload). Each
            only when its Home Manager module is on (`programs.<app>.enable`):
            Stylix's hex target for it goes off, then yazi: its preset theme
            (palette names) and bat's `base16-256` for code previews; bat and
            delta: `base16-256`; fzf: `--color=16`; atuin: the `spectra`
            theme; lsd: a palette colors.yaml. All back with theming off.
        '';
    };

    config = lib.mkMerge [
        # Stylix's fish target (base16-fish) writes palette escape codes into
        # every new terminal, over kitty's live colours, and sets universal
        # fish colours. Your own setting wins.
        (lib.optionalAttrs (options ? stylix.targets.fish.enable) {
            stylix.targets.fish.enable = lib.mkIf (on "kitty" || on "fish") (lib.mkDefault false);
        })
        (stylixOff "yazi")
        (stylixOff "bat")
        (stylixOff "fzf")
        (lib.mkIf (term "yazi") {
            programs.yazi.theme.mgr.syntect_theme = lib.mkDefault base16Tm;
        })
        (lib.mkIf (term "bat") {
            programs.bat.config.theme = lib.mkDefault "base16-256";
        })
        (lib.optionalAttrs (options ? programs.delta.options) {
            programs.delta.options = lib.mkIf (term "delta") {syntax-theme = lib.mkDefault "base16-256";};
        })
        (lib.mkIf (term "fzf") {
            programs.fzf.defaultOptions = ["--color=16"];
        })
        (lib.mkIf (term "atuin") {
            xdg.configFile."atuin/themes/spectra.toml".source = ../../palette/atuin.toml;
            # Over a theme name of your own, like btop's pointer.
            programs.atuin.settings.theme.name = lib.mkOverride 90 "spectra";
        })
        (lib.mkIf (term "lsd") {
            programs.lsd.colors = lib.mkDefault ../../palette/lsd-colors.yaml;
        })
    ];
}
