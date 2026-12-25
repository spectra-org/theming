# programs.spectra.theming: light/dark beyond GTK 4 (132, 133): the dconf
# target's command, icon variants and its step after a switch (the cursor
# target's `cursor-theme` too), the
# D-Bus-activated portal, the kvantum theme's name.
{
    config,
    lib,
    pkgs,
    options,
    ...
}: let
    th = config.programs.spectra.theming;
    on = name: th.enable && lib.elem name th.apps;
    stylixIcons = lib.attrByPath ["stylix" "icons"] {} config;
    portalName = "org.freedesktop.impl.portal.desktop.spectra";
    # The dconf keys this switch writes that the dconf target holds too
    # (Stylix's gnome target: color-scheme "default" with polarity "either").
    iface = lib.attrByPath ["dconf" "settings" "org/gnome/desktop/interface"] {} config;
    gvariant = s: "'${lib.replaceStrings ["\\" "'"] ["\\\\" "\\'"] s}'";
    # HM's gtk module writes cursor-theme too (Stylix's cursor): the cursor target's key.
    held = lib.optionals (on "dconf") ["color-scheme" "icon-theme"] ++ lib.optional (on "cursor") "cursor-theme";
    switched =
        lib.concatMap (k:
            lib.optional (lib.isString (iface.${k} or null))
            "/org/gnome/desktop/interface/${k}=${gvariant iface.${k}}")
        held;
    dbusRun = "${pkgs.dbus}/bin/dbus-run-session --dbus-daemon=${pkgs.dbus}/bin/dbus-daemon";
in {
    options.programs.spectra.theming.portal.activation = lib.mkEnableOption ''
        D-Bus activation of `spectra-theming portal` (experimental): while
        the service is not running (at login before it, after it stopped),
        the settings portal still says the last light/dark and accent
        theming left, instead of falling back to dconf. Needs `gtk` in
        `apps` and `programs.spectra.theming.portal` (NixOS); the
        activation goes when this or theming is turned off'';

    config = lib.mkMerge [
        (lib.mkIf (on "dconf") {
            programs.spectra.theming.settings = {
                dconf.command = lib.mkDefault "${pkgs.dconf}/bin/dconf";
                icons.variants = lib.mkIf ((stylixIcons.enable or false) && (stylixIcons.light or null) != null && (stylixIcons.dark or null) != null) (lib.mkDefault {
                    inherit (stylixIcons) light dark;
                });
            };
        })
        # Home Manager's dconf step writes those keys at every switch: theming's
        # value goes back right after it (your prior kept); a no-op while
        # theming is off or has not written the key yet.
        (lib.mkIf ((on "dconf" || on "cursor") && switched != []) {
            home.activation.spectraThemingDconf = config.lib.dag.entryAfter ["dconfSettings"] ''
                if [[ -v DBUS_SESSION_BUS_ADDRESS ]]; then spectraDbus=""; else spectraDbus=${lib.escapeShellArg dbusRun}; fi
                run $spectraDbus ${th.package}/bin/spectra-theming after-switch ${lib.escapeShellArgs switched} || true
                unset spectraDbus
            '';
        })
        # The portal from what serve left, while serve is not running.
        (lib.mkIf (on "gtk" && th.portal.activation) {
            xdg.dataFile."dbus-1/services/${portalName}.service".text = ''
                [D-BUS Service]
                Name=${portalName}
                Exec=${th.package}/bin/spectra-theming portal
                SystemdService=spectra-theming-portal.service
            '';
            systemd.user.services.spectra-theming-portal = {
                Unit.Description = "Spectra theming's settings portal (while the service is not running)";
                Service = {
                    Type = "dbus";
                    BusName = portalName;
                    ExecStart = "${th.package}/bin/spectra-theming portal";
                };
            };
        })
        # Kvantum's theme by name: the service keeps ~/.config/Kvantum/Spectra
        # (Stylix's qt target stays: style, platform theme, fonts, icons).
        (lib.optionalAttrs (options ? qt.kvantum.settings) {
            qt.kvantum = lib.mkIf (on "kvantum") {
                enable = lib.mkDefault true;
                settings.General.theme = lib.mkOverride 90 "Spectra";
            };
        })
    ];
}
