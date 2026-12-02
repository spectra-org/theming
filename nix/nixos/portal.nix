# programs.spectra.theming.portal: spectra-theming as xdg-desktop-portal's first Settings backend.
{
    config,
    lib,
    pkgs,
    ...
}: let
    cfg = config.programs.spectra.theming.portal;
    # Only the backend's description: the service itself is home-manager's.
    portal = pkgs.runCommandLocal "spectra-theming-portal" {} ''
        install -Dm644 ${../spectra.portal} $out/share/xdg-desktop-portal/portals/spectra.portal
    '';
    settings = "org.freedesktop.impl.portal.Settings";
in {
    options.programs.spectra.theming.portal = {
        enable = lib.mkEnableOption ''
            spectra-theming as the first Settings backend of xdg-desktop-portal, for
            home-manager's `programs.spectra.theming.apps = [ "gtk" ]`: GTK 4 and
            libadwaita apps then recolour live and follow Spectra's light/dark.
            Runtime only (nothing saved, no dconf); while the service is not running
            the next backends answer (or, with home-manager's
            `programs.spectra.theming.portal.activation`, `spectra-theming portal`
            from what the service left). Takes effect when xdg-desktop-portal
            restarts (the next login)'';
        desktops = lib.mkOption {
            type = lib.types.listOf lib.types.str;
            default = ["hyprland"];
            description = ''
                The `xdg.portal.config` desktops (XDG_CURRENT_DESKTOP) that get
                `spectra` first for Settings.'';
        };
        next = lib.mkOption {
            type = lib.types.listOf lib.types.str;
            default = ["gtk"];
            description = ''
                The Settings backends after `spectra`: what answers everything it
                does not say, and everything while it is not running (your dconf
                settings through xdg-desktop-portal-gtk by default).'';
        };
    };

    config = lib.mkIf cfg.enable {
        xdg.portal.extraPortals = [portal];
        xdg.portal.config = lib.genAttrs cfg.desktops (_: {
            ${settings} = ["spectra"] ++ cfg.next;
        });
    };
}
