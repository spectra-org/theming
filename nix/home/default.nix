# programs.spectra.theming: other apps follow Spectra's colours live (homeManagerModules.spectra-theming).
_: {
    imports = [
        (import ((import ../sources.nix).kit + "/nix/modules/lib/app.nix") {
            name = "theming";
            file = "theming.toml";
            package = ../package.nix;
            options = ../options/generated/theming.nix;
            example = ''{ targets.mine = { template = ./mine.mustache; file = "mine.conf"; reload = [ "pkill" "-USR1" "mine" ]; }; }'';
            what = ''
                theming (116): kitty, btop, tmux, Hyprland, Vesktop, fish, Neovim and starship follow
                Spectra's colours live (`apps`); everything lives in
                $XDG_STATE_HOME/spectra/theming, `spectra-theming off` hands the apps
                their Stylix colours back, and turning this off removes it all'';
        })
        ./apps.nix
        ./fallback.nix
        ./starship.nix
        ./integrations.nix
        ./files.nix
        ./stylix.nix
        ./wrappers.nix
        ./terminal.nix
        ./live.nix
        ./cursor.nix
    ];
}
