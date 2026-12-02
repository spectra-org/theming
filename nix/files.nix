# Each built-in target's file (the public path contract, README "Paths") and the line an app's config uses to read it.
{state}: let
    q = s: ''"${s}"'';
in {
    kitty = {
        path = "${state}/kitty.conf";
        # include, not globinclude: kitty 0.50 fails on an absolute globinclude pattern.
        includeLine = "include ${state}/kitty.conf";
    };
    tmux = {
        path = "${state}/tmux.conf";
        includeLine = "source-file -q ${state}/tmux.conf";
    };
    hyprland = {
        path = "${state}/hyprland.lua";
        includeLine = "pcall(dofile, ${q "${state}/hyprland.lua"})";
    };
    btop = {
        path = "${state}/btop.theme";
        includeLine = "color_theme = ${q "${state}/btop.theme"}";
    };
    gtk = {
        path = "${state}/gtk.css";
        includeLine = ''@import url("file://${state}/gtk.css");'';
    };
    fish = {
        path = "${state}/fish.fish";
        includeLine = "source ${../hooks/theming.fish}";
    };
    nvim = {
        path = "${state}/nvim.lua";
        includeLine = "dofile(${q "${../hooks/nvim.lua}"})";
    };
    starship = {
        path = "${state}/starship.toml";
        includeLine = null;
    };
    vesktop = {
        path = "${state}/vesktop/spectra.theme.css";
        includeLine = null;
    };
    obsidian = {
        path = "${state}/obsidian/spectra.css";
        includeLine = null;
    };
    zen = {
        path = "${state}/zen.css";
        includeLine = null;
    };
    vimium = {
        path = "${state}/vimium.css";
        includeLine = null;
    };
    signal = {
        path = "${state}/signal.css";
        includeLine = null;
    };
    element = {
        path = "${state}/element.css";
        includeLine = null;
    };
    teams = {
        path = "${state}/teams.css";
        includeLine = null;
    };
    prism = {
        path = "${state}/prism/theme.json";
        includeLine = null;
    };
    # The hook follows the file and puts your values back when it is gone.
    qutebrowser = {
        path = "${state}/qutebrowser.py";
        includeLine = "config.source(${q "${../hooks/qutebrowser.py}"})";
    };
    # The base16 scheme for other tools; palette.json beside it has the same colours.
    palette = {
        path = "${state}/palette.yaml";
        includeLine = null;
    };
    # A data directory (icons/hicolor/scalable/apps/<name>.svg in it), first in the session's search path.
    icons = {
        path = "${state}/share";
        includeLine = "XDG_DATA_DIRS=${state}/share:$XDG_DATA_DIRS";
    };
}
