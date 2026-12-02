# programs.spectra.theming.stylixTargetsOff: Stylix's colour targets off for the themed apps.
{
    config,
    lib,
    options,
    ...
}: let
    th = config.programs.spectra.theming;
    targets = (import ../stylix-map.nix).targets;
    chosen = app: th.enable && lib.elem app th.apps && (lib.elem "all" th.stylixTargetsOff || lib.elem app th.stylixTargetsOff);
    # Only targets this Stylix has: a renamed or missing one is skipped, not an error.
    off = app: target:
        lib.optionalAttrs (lib.hasAttrByPath ["stylix" "targets" target "enable"] options) {
            stylix.targets.${target}.enable = lib.mkIf (chosen app) (lib.mkDefault false);
        };
in {
    options.programs.spectra.theming.stylixTargetsOff = lib.mkOption {
        type = lib.types.listOf (lib.types.enum (["all"] ++ lib.attrNames targets));
        default = [];
        example = ["all"];
        description = ''
            Apps in `apps` whose Stylix colour targets go off (`"all"`: every
            app in `apps` that has one), so Spectra is their one colour source
            and Stylix keeps fonts, cursor, icons and the base GTK/Qt theme.
            The targets per app: ${lib.concatStringsSep ", " (lib.mapAttrsToList (a: ts: "${a} → ${lib.concatStringsSep "/" ts}") targets)};
            gtk stays on (theming's import comes after it). Each is a default,
            so your own `stylix.targets.<x>.enable` wins. With a hook target
            (fish, nvim, starship, zen, qutebrowser) off, `spectra-theming off`
            then shows the app's own colours, not Stylix's.
        '';
    };
    config = lib.mkMerge (lib.concatLists (lib.mapAttrsToList (app: ts: map (off app) ts) targets));
}
