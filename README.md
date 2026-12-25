# Spectra Theming

Makes your other programs follow Spectra's colours, live.

## Features

- kitty, tmux, btop, Hyprland borders, GTK, Zen, Vesktop, Signal, Element, Neovim, fish and more recolour without a restart when the scheme or wallpaper changes.
- Writes only to `~/.local/state/spectra/theming/` and never edits your configs. Each app loads that file after its own colours, so without it you get your colours.
- `spectra-theming off` gives every app its own colours back, `revert` removes everything it wrote. Turning the module off runs `revert` for you.
- Nothing is themed until you list it in `apps`.
- Follows the `theme.json` the [Spectra shell](https://github.com/spectra-org/shell) writes, or your own. It needs nothing else of the shell.

## Install

```nix
# flake.nix
inputs.spectra-theming.url = "github:spectra-org/theming";

# home-manager
imports = [ inputs.spectra-theming.homeManagerModules.default ];
programs.spectra.theming = {
  enable = true;
  apps = [ "kitty" "tmux" "btop" "gtk" "hyprland" ];
};
```

With the Spectra shell's module only the `programs.spectra.theming` part is needed. Home Manager adds the include line to each app it manages.

## Usage

```sh
spectra-theming status   # every file it wrote
spectra-theming off      # your own colours back; `on` resumes
spectra-theming revert   # remove everything it wrote
```

## Configuration

Every setting and program: [spectra-org.github.io/apps/theming](https://spectra-org.github.io/apps/theming). Stylix, GTK 4 live updates, include lines for configs Home Manager doesn't manage, the stable file paths and per-app setup are in [`docs/details.md`](docs/details.md). The Zen and Electron loaders, the Prism patch, the qutebrowser hook, dconf, Kvantum and the cursor theme are experimental.

## Development

```sh
nix develop -c cargo test --workspace
nix flake check
```

## License

GPL-3.0-only. Some templates derive from MIT code (Stylix, Catppuccin, tinted-theming), see `THIRD_PARTY.md`.
