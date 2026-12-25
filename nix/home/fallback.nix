# theming.settings.fallback: what `spectra-theming off` hands the apps back (Stylix's colours, else Spectra's Catppuccin).
{
    config,
    lib,
    pkgs,
    ...
}: let
    th = config.programs.spectra.theming;
    keys = map (i: "base0${lib.toUpper (lib.toHexString i)}") (lib.range 0 15);
    stylix = lib.attrByPath ["lib" "stylix" "colors" "withHashtag"] null config;
    theme = pkgs.writeText "spectra-theming-fallback.json" (builtins.toJSON {
        version = 1;
        scheme = "fallback";
        mode = (import ../stylix-map.nix).mode (lib.attrByPath ["stylix" "polarity"] "dark" config);
        base16 =
            if stylix != null
            then lib.genAttrs keys (k: stylix.${k})
            else lib.importJSON ../../schemes/catppuccin-macchiato.base16.json;
    });
    # Every built-in rendered with it. The hook targets need none: their hooks
    # undo them in memory. Obsidian's is an empty snippet: off, the vault's own theme shows.
    dir = pkgs.runCommand "spectra-theming-fallback" {} (''
            ${th.package}/bin/spectra-theming render --theme ${theme} --out $out \
              ${lib.concatStringsSep " " (lib.filter (a: !lib.elem a ["vesktop" "fish" "nvim" "starship" "obsidian" "zen" "zen-web" "vimium" "signal" "element" "teams" "qutebrowser" "icons" "palette" "dconf" "cursor"]) th.apps)}
        ''
        + lib.optionalString (lib.elem "obsidian" th.apps) ''
            mkdir -p $out/obsidian
            echo '/* Spectra theming is off: your own theme. */' > $out/obsidian/spectra.css
        '');
in {
    config = lib.mkIf th.enable {
        programs.spectra.theming.settings.fallback = lib.mkDefault "${dir}";
    };
}
