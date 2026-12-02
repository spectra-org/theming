# programs.spectra.theming.files and .hyprland: where each target's file is and the line that reads it, for configs Home Manager doesn't write.
{
    config,
    lib,
    options,
    ...
}: let
    cfg = config.programs.spectra;
    th = cfg.theming;
    files = import ../files.nix {state = "${config.xdg.stateHome}/spectra/theming";};
    file = lib.types.submodule {
        options = {
            path = lib.mkOption {
                type = lib.types.str;
                readOnly = true;
                description = "The target's file (it exists only while the target is live; `vesktop`, `obsidian`, `prism`: the source the service copies into Vencord's themes folder, your vaults and Prism's themes folder).";
            };
            includeLine = lib.mkOption {
                type = lib.types.nullOr lib.types.str;
                readOnly = true;
                description = "The line your config of that app needs to read it (null: no single line; see README.md).";
            };
        };
    };
in {
    options.programs.spectra.theming = {
        files = lib.mkOption {
            type = lib.types.attrsOf file;
            readOnly = true;
            default = files;
            defaultText = lib.literalMD "every built-in target under `$XDG_STATE_HOME/spectra/theming/`";
            example = lib.literalExpression ''
                # a kitty or tmux built with wrapper modules, not programs.kitty/tmux:
                extraConfig = config.programs.spectra.theming.files.kitty.includeLine;
            '';
            description = ''
                Each built-in target's file and the line that reads it, for app
                configs Home Manager doesn't write (wrapped kitty or tmux, your own
                hyprland.lua). `path` is `$XDG_STATE_HOME/spectra/theming/<file>`,
                a stable contract. `includeLine`, after your own colours: kitty
                `include …`, tmux `source-file -q …`, Hyprland `pcall(dofile, …)`,
                fish `source <hook>` and nvim `dofile(<hook>)` are fine without the
                file; btop `color_theme = …` and GTK `@import …` are pointers that
                need it (`off` leaves your fallback in it; drop them before a revert).
            '';
        };
        hyprland = {
            includeLine = lib.mkOption {
                type = lib.types.str;
                readOnly = true;
                default = files.hyprland.includeLine;
                defaultText = lib.literalExpression ''pcall(dofile, "''${config.xdg.stateHome}/spectra/theming/hyprland.lua")'';
                description = ''
                    The line for your hyprland.lua, after your own colours. Optional:
                    the service applies the colours at runtime (`hyprctl eval`) and
                    again after every config reload; the line only covers the moment
                    between Hyprland's start and the service's.
                '';
            };
            inConfig = lib.mkOption {
                type = lib.types.bool;
                default = false;
                description = ''
                    Add `includeLine` to ~/.config/spectra/hyprland.lua (needs
                    `programs.spectra.hyprland.enable`). Off: the colours are applied
                    at runtime only, and nothing in your Hyprland config names
                    Spectra's file.
                '';
            };
        };
    };

    # Without the shell's module there is no Spectra Hyprland file to put the line in.
    config = lib.optionalAttrs (options.programs.spectra ? hyprland) (lib.mkIf (th.enable && lib.elem "hyprland" th.apps && th.hyprland.inConfig && cfg.hyprland.enable) {
        programs.spectra.hyprland.extraLua = th.hyprland.includeLine;
    });
}
