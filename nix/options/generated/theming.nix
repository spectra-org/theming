# Generated from Spectra's Rust config types (107). Do not edit by hand:
# run spectra-org/shell/tools/nix-options/gen (the test spectra-org/shell/crates/spectra/tests/nix_options.rs
# fails while this file and the Rust types differ).
{ lib, o }:
let
  t = lib.types;
  d.Colours = t.enum [ "ansi" "truecolor" ];
  d.Cursor = t.submodule { options = {
    fallback = o.opt { type = t.str; description = "The cursor theme Hyprland gets back at `off` and a revert (a name for\n`hyprctl setcursor`); none: Hyprland keeps theming's until its\nrestart. Home Manager: Stylix's cursor name."; rust = null; };
    hyprctl = o.opt { type = t.str; description = "The hyprctl command. Default: `hyprctl` from PATH."; rust = null; };
    size = o.opt { type = (t.ints.between 8 256); description = "The cursor size in px (Hyprland's; the XCursor files hold it, 1.5×\nand 2×). Default 24; Home Manager: Stylix's."; rust = null; };
    source = o.opt { type = t.str; description = "The cursor theme to recolour: its folder, with SVG cursors in\n`cursors_scalable/` (catppuccin-cursors, any flavour). Needed by the\n`cursor` target. Home Manager: Stylix's cursor."; rust = null; };
  }; };
  d.Dconf = t.submodule { options = {
    command = o.opt { type = t.str; description = "The dconf command (`dconf read|write|reset`). Default: `dconf` from\nPATH; Home Manager sets the packaged one."; rust = null; };
  }; };
  d.Icons = t.submodule { options = {
    style = o.opt { type = d.Style; description = "Which theme colours the icons take: `primary` (default) or `tonal`.\n\n- `primary`: The packaged look in the theme's colours: a surface tile, primary strokes, a tertiary accent (with Catppuccin: the packaged icons exactly).\n- `tonal`: One hue: a primary-container tile, light strokes on it, the primary as the accent."; rust = "primary"; };
    variants = o.opt { type = d.Variants; description = "The icon theme for each mode (e.g. `Papirus-Light`/`Papirus-Dark`),\nswitched live in dconf's `icon-theme` by the `dconf` target (needs\nit). Home Manager: Stylix's `icons.light`/`icons.dark` by default."; };
  }; };
  d.Kind = t.enum [ "include" "pointer" ];
  d.Kvantum = t.submodule { options = {
    dir = o.opt { type = t.str; description = "Kvantum's config folder; the theme is copied to `<dir>/Spectra/`\n(only while the folder exists). Default: `$XDG_CONFIG_HOME/Kvantum`."; rust = null; };
  }; };
  d.Mail = t.enum [ "filter" "theme" "original" ];
  d.Obsidian = t.submodule { options = {
    vaults = o.opt { type = (t.listOf t.str); description = "Vault folders (absolute, or relative to your home) that get the\nsnippet, a copy at `<vault>/.obsidian/snippets/spectra.css`, besides\nthe ones `spectra-theming obsidian add` chose. Switch the `spectra`\nsnippet on once per vault (Settings → Appearance → CSS snippets)."; rust = [ ]; };
  }; };
  d.Preview = t.enum [ "all" "fast" "none" ];
  d.Prism = t.submodule { options = {
    themes = o.opt { type = t.str; description = "Prism Launcher's themes folder, where the target's theme is copied as\n`Spectra/theme.json` (only while the folder exists). Default:\n`$XDG_DATA_HOME/PrismLauncher/themes`."; rust = null; };
  }; };
  d.Style = t.enum [ "primary" "tonal" ];
  d.TargetConfig = t.submodule { options = {
    colours = o.opt { type = d.Colours; description = "`ansi` (terminal palette indices: what is already printed recolours\nwith the terminal's live palette) or `truecolor` (hex). Default: `ansi`\nfor the terminal targets that have it (`fish`, `tmux`, `starship`)."; rust = null; };
    enable = o.opt { type = t.bool; description = "Render and reload this target."; rust = true; };
    fallback = o.opt { type = t.str; description = "This target's fallback file instead of `<fallback>/<file>`."; rust = null; };
    file = o.opt { type = t.str; description = "The file name inside `$XDG_STATE_HOME/spectra/theming/` (one\ndirectory deep at most). Default: the built-in one."; rust = null; };
    kind = o.opt { type = d.Kind; description = "`include` (the app reads it as an extra; missing means your colours)\nor `pointer` (the app's theme setting names it). Your own targets only."; rust = null; };
    reload = o.opt { type = (t.listOf t.str); description = "A command run after each render (`{file}`: the rendered file).\nDefault: the built-in reload; for your own targets none."; rust = null; };
    template = o.opt { type = t.str; description = "A template file (base16 and role tags, see the README); default: the\nbuilt-in one."; rust = null; };
  }; };
  d.Variants = t.submodule { options = {
    dark = o.req { type = t.str; description = "The icon theme while Spectra is dark."; };
    light = o.req { type = t.str; description = "The icon theme while Spectra is light."; };
  }; };
  d.Vesktop = t.submodule { options = {
    themes = o.opt { type = t.str; description = "Vencord's themes folder, where the target's `spectra.theme.css` is\ncopied (Vencord watches it). Default: `$XDG_CONFIG_HOME/vesktop/themes`;\nDiscord with Vencord: `~/.config/Vencord/themes`."; rust = null; };
  }; };
  d.Web = t.submodule { options = {
    accent = o.opt { type = t.str; description = "The accent the styles use (a Catppuccin colour name: `blue` is\nSpectra's base0D, `mauve` base0E, …)."; rust = "blue"; };
    lessc = o.opt { type = t.str; description = "The LESS compiler. Default: `lessc` on PATH; the home-manager module\nsets nixpkgs' lessc."; rust = null; };
    mail = o.opt { type = d.Mail; description = "Mail bodies in Proton Mail (the `proton` style leaves them light, as\nsent): `filter` maps every mail's colours onto Spectra's (white →\nbackground, black → text, hues kept, images toned back; like Dark\nReader's filter mode), `theme` (default) colours only mails that set none\nand keeps the mail as designed (its own dark CSS never fires),\n`original` leaves them as sent.\n\n- `filter`: Every mail's colours mapped onto Spectra's (white → background, black → text, hues kept, images toned back), like Dark Reader's filter mode: readable whatever colours the sender set.\n- `theme`: Spectra's colours only where the mail sets none; mails with their own backgrounds stay as sent, and its own dark-mode CSS never fires (the frame is light): the mail looks as designed.\n- `original`: As sent (Catppuccin's choice): light."; rust = "theme"; };
    options = o.opt { type = (t.attrsOf (t.attrsOf t.str)); description = "A style's own options (its `@var`s, as in Stylus), by style, e.g.\n`{ github = { zen = \"1\" } }`. Values are LESS. Default: the style's."; rust = { }; };
    styles = o.opt { type = (t.listOf t.str); description = "Catppuccin userstyles to render for the `zen-web` target, by their\nfolder in catppuccin/userstyles (`styles/<name>`), e.g. `proton`,\n`github`, `youtube`. Each applies only to its own site. Built in:\n`spectra-docs`, Spectra's docs site in your theme's colours."; rust = [ ]; };
    userstyles = o.opt { type = t.str; description = "A catppuccin/userstyles checkout (with `lib/` and `styles/`). The\nhome-manager module sets a pinned copy."; rust = null; };
  }; };
  d.Zen = t.submodule { options = {
    light_frames = o.opt { type = (t.listOf t.str); description = "Sites (domains, with their subdomains) whose embedded frames keep a\nlight `prefers-color-scheme` while the page itself follows Spectra's\nmode: a webmail's message frame, so a newsletter looks as designed\nand only the page around it goes dark. Every other frame follows the\npage. Default: none (Proton Mail has `web.mail = \"theme\"`)."; rust = [ ]; };
  }; };
in
{
  cursor = o.opt { type = d.Cursor; description = "The cursor target (experimental): a cursor theme in the theme's\ncolours, applied live (Hyprland, dconf's `cursor-theme`)."; };
  dconf = o.opt { type = d.Dconf; description = "The dconf target (experimental, off unless listed): light/dark and\n`icons.variants` in dconf, the prior values put back by `off`/`revert`."; };
  enable = o.opt { type = t.bool; description = "Recolour other apps with Spectra's theme (the targets below).\nDefault: on in theming.toml (its own file), off as `[theming]` in config.toml."; rust = true; };
  fallback = o.opt { type = t.str; description = "A directory with each target's file rendered with your own (Stylix)\ncolours, written back by `off` and on a revert. The home-manager module\nbuilds it from Stylix's colours."; rust = null; };
  icons = o.opt { type = d.Icons; description = "The icons target: Spectra's app icons in the theme's colours."; };
  kvantum = o.opt { type = d.Kvantum; description = "The kvantum target's folder (experimental)."; };
  obsidian = o.opt { type = d.Obsidian; description = "The obsidian target's vaults."; };
  preview = o.opt { type = d.Preview; description = "While the wallpaper picker previews a picture: `all` (default) recolours\nevery app once the selection rests `preview_delay_ms` (GTK and Zen's\nweb pages a little later), `fast` only the quick ones (GTK and web pages\nfollow the pick), `none` no app (they all follow the pick)."; rust = "all"; };
  preview_delay_ms = o.opt { type = (t.ints.between 0 5000); description = "How long the picker's selection rests before apps follow its preview,\nin ms. Default 300."; rust = null; };
  prism = o.opt { type = d.Prism; description = "The prism target's folder."; };
  targets = o.opt { type = (t.attrsOf d.TargetConfig); description = "Targets by name. Built-in: `kitty`, `btop`, `tmux`, `hyprland`,\n`vesktop`, `fish`, `nvim`, `starship`, `obsidian`, `gtk`, `zen`,\n`zen-web`, `vimium`, `icons`, `palette` (palette.yaml and palette.json, the\nbase16 colours for other tools), `kvantum` (a Kvantum theme `Spectra`,\nfor Qt apps at their start), `cursor` (the `cursor` table), `dconf` (only the ones listed and enabled run; `starship` needs\n`template`, your starship.toml with `palette = \"spectra\"`; `zen-web`\nneeds `web`); any other name is your own and needs `template` and `file`."; };
  theme = o.opt { type = t.str; description = "The theme.json to follow. Default: Spectra's\n(`$XDG_STATE_HOME/spectra/theme.json`)."; rust = null; };
  vesktop = o.opt { type = d.Vesktop; description = "The vesktop target's folder."; };
  web = o.opt { type = d.Web; description = "Web pages (the `zen-web` target): Catppuccin userstyles for the sites\nyou pick, in Spectra's colours, live in Zen (instead of Stylus)."; };
  zen = o.opt { type = d.Zen; description = "The zen target's settings."; };
}
