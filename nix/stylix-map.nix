# What theming's Nix side knows about Stylix; plain data, so the checks read it too.
{
    # Theming app -> the Stylix targets writing that app's colours. gtk is left
    # out on purpose: theming's gtk.css import comes after Stylix's colours.
    targets = {
        kitty = ["kitty"];
        btop = ["btop"];
        tmux = ["tmux"];
        hyprland = ["hyprland"];
        vesktop = ["vesktop" "nixcord"];
        fish = ["fish"];
        nvim = ["neovim" "nixvim" "nvf" "vim"];
        starship = ["starship"];
        obsidian = ["obsidian"];
        zen = ["zen-browser"];
        qutebrowser = ["qutebrowser"];
    };
    # Stylix's polarity as the fallback theme's mode: "either" claims neither,
    # and every target takes only "dark" or "light".
    mode = polarity:
        if polarity == "light"
        then "light"
        else "dark";
}
