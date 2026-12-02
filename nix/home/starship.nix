# theming's starship target: your starship settings with Spectra's palette, which the fish hook points STARSHIP_CONFIG at.
{
    config,
    lib,
    pkgs,
    ...
}: let
    th = config.programs.spectra.theming;
    starship = config.programs.starship or {enable = false;};
    palette =
        if (th.settings.targets.starship.colours or null) == "truecolor"
        then ../../crates/theming-core/src/templates/starship.toml
        else ../../crates/theming-core/src/templates/starship.ansi.toml;
    template = (pkgs.formats.toml {}).generate "spectra-theming-starship.toml" (starship.settings
        // {
            palette = "spectra";
            palettes = (starship.settings.palettes or {}) // (lib.importTOML palette).palettes;
        });
    reachable = starship.enable && (starship.presets or []) == [] && starship.settings != {};
in {
    config = lib.mkIf (th.enable && lib.elem "starship" th.apps && reachable) {
        programs.spectra.theming.settings.targets.starship.template = lib.mkDefault "${template}";
    };
}
