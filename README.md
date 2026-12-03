# Spectra Theming

Makes other programs follow Spectra's colours live: when the scheme changes or a new wallpaper brings new colours, kitty, tmux, btop, Hyprland's borders, GTK apps, Zen, Vesktop, Signal, Element, Neovim, fish and others recolour without a restart. Your own colours (Stylix or your config) stay the fallback, and everything theming wrote can be undone with one command.

It follows a `theme.json`: the one the [Spectra shell](https://github.com/spectra-org/shell) writes, or your own (the `theme` setting). It needs nothing else of the shell.

## How it stays out of your way

- It writes only into `~/.local/state/spectra/theming/` (plus, where an app only watches its own folder, a copy there: Obsidian, Vesktop, Prism, Kvantum). It never edits your configs.
- Each app reads that file after its own colours, so a missing file means your colours.
- `spectra-theming off` gives every running app its own colours back; `on` resumes; `revert` removes everything it wrote. Turning the module off runs `revert` for you.
- `spectra-theming status` lists every file it wrote.

Nothing is themed until you list it in `apps`. The parts that put code inside another app or write outside that folder (the Zen and Electron loaders, the Prism patch, the qutebrowser hook, dconf, Kvantum) are experimental.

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

The Spectra shell's module includes this app, so with it only `programs.spectra.theming` is needed. Home Manager adds the include line to each app it manages; for configs it doesn't, the lines are in `docs/details.md`. GTK 4 apps recolour live only with the NixOS part (`nixosModules.default`, `programs.spectra.theming.portal.enable = true`); GTK 3 and Qt apps take the colours at their next start. With Stylix, `programs.spectra.theming.stylixTargetsOff = [ "all" ]` hands the colours of those apps to theming and keeps the rest of Stylix.

Every setting and every program: https://spectra-org.github.io/apps/theming. Per-app setup (Zen, Signal, Element, Prism, Obsidian, GTK), your own templates and how it works inside: `docs/details.md`.

## Paths

The file paths are a stable contract: each target writes `$XDG_STATE_HOME/spectra/theming/<file>` (`~/.local/state/spectra/theming/<file>`), with the file names from the targets table in `docs/details.md`. They change only with a new decision, and a test pins them. Home Manager gives each one as a value, so your Nix never spells it: `programs.spectra.theming.files.<target>.path` and `.includeLine`.

## Licence

GPL-3.0-only (`LICENSE`). Some templates derive from MIT code (Stylix, Catppuccin, tinted-theming); their notices are in `THIRD_PARTY.md`.
