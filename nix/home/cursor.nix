# programs.spectra.theming: the cursor target (shell 194): Stylix's cursor as source and fallback, the theme's names in ~/.local/share/icons, the env.
{
    config,
    lib,
    pkgs,
    ...
}: let
    th = config.programs.spectra.theming;
    on = th.enable && lib.elem "cursor" th.apps;
    state = "${config.xdg.stateHome}/spectra/theming";
    stylix = lib.attrByPath ["stylix" "cursor"] null config;
    hasStylix = stylix != null && (stylix.package or null) != null && (stylix.name or null) != null;
    # The slots and the link to the one in use; theming never writes outside its directory.
    names = ["spectra-cursor" "spectra-cursor-a" "spectra-cursor-b"];
in {
    config = lib.mkIf on {
        programs.spectra.theming.settings = {
            dconf.command = lib.mkDefault "${pkgs.dconf}/bin/dconf";
            cursor = lib.mkIf hasStylix {
                source = lib.mkDefault "${stylix.package}/share/icons/${stylix.name}";
                size = lib.mkDefault (stylix.size or 24);
                fallback = lib.mkDefault stylix.name;
            };
        };
        xdg.dataFile = lib.listToAttrs (map (n: {
                name = "icons/${n}";
                value.source = config.lib.file.mkOutOfStoreSymlink "${state}/share/icons/${n}";
            })
            names);
        # Apps started later take the slot in use through the link (next login).
        home.sessionVariables = {
            XCURSOR_THEME = lib.mkOverride 90 "spectra-cursor";
            HYPRCURSOR_THEME = lib.mkOverride 90 "spectra-cursor";
        };
        warnings = lib.optional (!hasStylix && (th.settings.cursor.source or null) == null) "programs.spectra.theming: cursor is on but settings.cursor.source is not set (no Stylix cursor to take it from).";
    };
}
