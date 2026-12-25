# Spectra Theming: details

For contributors and for setups beyond the README: how it works now, the CLI, per-part setup and where the code is.

Other apps follow Spectra's colours live (decision 116): kitty, btop, tmux,
Hyprland's borders, Vesktop, Zen, GTK 4/libadwaita apps, Signal, Element and
Prism Launcher (patched) recolour when the theme changes, fish and starship at the next prompt, Neovim and qutebrowser at once (they watch) (a
wallpaper scheme, a scheme switch). Stylix (or your own config) stays the base: every app
falls back to your own colours when Spectra's file is not there, and theming
can be undone completely at any time.

- `crates/theming-core` (`spectra-theming-core`): config (`theming.toml` or
  `[theming]`), the built-in targets and their templates (`src/templates/`),
  the template engine, the manifest. No I/O but the config.
- `crates/theming-service` (`spectra-theming`): `serve` (follows theme.json
  and the config), `portal` (the gtk portal alone, D-Bus activated), `status`, `off`, `on`, `revert`, `render`, `obsidian`. `out.rs` is the
  only code that writes; `reload.rs` and `portal/` (the gtk target's settings
  portal) the only ones that reach other processes. `electron` adds the
  Electron loader to an app's archive (build time).
- `electron/loader.js`: the Electron loader (Signal, Element); `prism/`: the
  Prism Launcher patch (live custom themes); `zen/`: the Zen loader.
- `nix/`: the package, the home-manager part (`programs.spectra.theming`) and
  the NixOS part (`programs.spectra.theming.portal`, for GTK).

It reads `$XDG_STATE_HOME/spectra/theme.json` (the contract, `spectra-theme-file`,
written by the Spectra daemon) and needs nothing else of Spectra. While the wallpaper
picker previews (`preview` in the file), apps follow once the selection rests
`preview_delay_ms` (300); GTK and web pages a little later (`preview = "all"`,
default), only with the pick (`"fast"`), or nothing until the pick (`"none"`).

## How it works now

- Data flow: the Spectra daemon (`this repo`) writes theme.json (`spectra-theme-file`, v1: roles, `base16`, `preview`) → `spectra-theming serve` watches it and its config → renders each enabled target's template (`theming-core`: `targets.rs`, `src/templates/`, `render.rs`) → writes through `out.rs` into `$XDG_STATE_HOME/spectra/theming/` (and the watched copies for Obsidian and Vesktop) → reloads the app through `reload.rs` (signals, `tmux source-file`, `hyprctl eval`) or the settings portal (`portal/`, gtk).
- The daemon does not start it and links nothing of it: it runs as its own user unit `spectra-theming` (home-manager `programs.spectra.theming.enable`), else `spectra-theming serve` by hand.
- Config: `SPECTRA_THEMING_CONFIG`, else `~/.config/spectra/theming.toml` (`enable` on there), else `[theming]` in config.toml (off there). Main keys: the targets (`programs.spectra.theming.apps`), `preview = "all"|"fast"|"none"`, `preview_delay_ms = 300`, per-target tables (e.g. `vesktop.themes`, `prism.themes`, `icons.style`).
- Every app keeps your own (Stylix) colours as the base: an include after yours or a pointer that `off` fills with your fallback; a missing file means your colours.
- `manifest.json` in the theming directory lists every file written; `spectra-theming status` prints it, `off`/`on` pause and resume, `revert` removes everything (the home-manager activation runs it once theming is off).
- Loaders and hooks the targets install live beside the crates: `zen/` (Zen chrome and web pages), `electron/` (Signal, Element), `prism/` (Prism patch), `hooks/` (fish, nvim, qutebrowser), `palette/` (atuin and lsd themes in the terminal's palette indices, so kitty's live palette recolours them).
- Runtime choices that config can't name stably (which Obsidian vaults) are made with `spectra-theming obsidian list|add|remove`.
- History: decisions 116 (live app theming, all slices), 124 (app icons in the theme's colours, the `icons` target), 187 (each app ships its icon template, theming finds it), 131 (Stylix only as the base: `stylixTargetsOff`, the `palette` target), 132 (the `dconf` target, `icons.variants`, the activatable portal; Kvantum probed), 133 (the `kvantum` target, `after-switch` for dconf, Dark Reader and Vesktop's splash measured), 194 (the `cursor` target) ([shell: docs/decisions](https://github.com/spectra-org/shell/blob/master/docs/decisions)).

## With Stylix (131)

Stylix keeps fonts, cursor, icons, the base GTK/Qt theme and boot; Spectra
owns the live colours and light/dark:
- One seed file: `theme.scheme` (and music's) may be the path of the base16
  YAML Stylix is built with, e.g. `"${pkgs.base16-schemes}/share/themes/<name>.yaml"`.
- `programs.spectra.theming.stylixTargetsOff = ["all"]` (or a list of apps)
  turns off Stylix's colour target of every app in `apps` that has one
  (zen → `zen-browser`, nvim → `neovim`/`nixvim`/`nvf`/`vim`, vesktop →
  `vesktop`/`nixcord`; the option text lists them). gtk stays on: theming's
  import comes after Stylix's colours. A default only: your own
  `stylix.targets.<x>.enable` wins. With a hook target off (fish, nvim,
  starship, zen, qutebrowser), `spectra-theming off` shows the app's own
  colours instead of Stylix's.
- Stylix's `polarity = "either"` gives the fallback (`off`) `mode = "dark"`.
- Element in `apps`: `setting_defaults.use_system_theme = true` (a default),
  so its light/dark base follows the portal's color-scheme.

Light/dark that can't follow live:
- qutebrowser: `colors.webpage.preferred_color_scheme` (from the mode) is read
  only at its start; the hook sets it while config.py is read, so the next
  start is right (Stylix's qutebrowser target sets it only with polarity
  "dark"). Its own colours follow at once. `colors.webpage.darkmode` is yours
  and darkens pages in light mode too.
- Dark Reader (133, measured on 4.9.135): never written. It has no managed
  storage (Firefox's `3rdparty.Extensions` policy reaches nothing), takes no
  outside messages and reads its settings at start. Its automation "system"
  (behaviour "OnOff") follows Spectra's light/dark live: it asks
  `prefers-color-scheme` in its background page, which follows the browser's
  system scheme, i.e. the settings portal's color-scheme (Spectra's while the
  gtk target's portal runs; dconf otherwise, live with the `dconf` target),
  **not** Zen's content scheme, which only web pages get
  (`tools/zen-theming-test/extension-scheme.sh`). Its dark-scheme colours
  stay what you seed them with. Pages that honour `prefers-color-scheme`
  follow Zen's content scheme without it.
- Vesktop's splash (133): Vesktop records Discord's colours (the vesktop
  target's) into its own `settings.json` on load and exit and shows them at
  the next start, but only when that file is writable; nixcord links it
  read-only, so static `splashColor`/`splashBackground` from your Nix win.
  Theming never writes it.
- A Home Manager switch writes Stylix's `color-scheme` ("default" with
  polarity "either"); with `dconf` in `apps` a step right after it
  (`spectra-theming after-switch`) puts theming's value back and keeps your
  prior (133).

## The rules (116)

1. Writes only to `$XDG_STATE_HOME/spectra/theming/`. Never your configs, dconf,
   an app's saved settings, or a terminal (no escape sequences, nothing
   replayed into launched apps). One exception: copies of a target's file in
   the folder its app watches, only while that target runs: the snippet in an
   Obsidian vault you chose, `spectra.theme.css` in Vencord's themes folder.
   And the Kvantum theme in `~/.config/Kvantum/Spectra/` (133), a pointer
   like Prism's copy.
   Each is removed only while it still holds what theming wrote. And one
   opt-in exception for dconf (132): the `dconf` target writes
   `color-scheme` and `icon-theme`, nothing else; your value before is kept
   in the manifest and put back by `off` and a revert while the key still
   holds theming's (a value you or a switch set since stays). The `cursor`
   target (shell 194) writes `cursor-theme` the same way.
2. `manifest.json` there lists every file written (and those copies and dconf keys).
3. Each app reads Spectra's file so that a missing file means your colours:
   an *include* after your own (kitty, tmux, Hyprland, Vesktop), or a *pointer*
   (btop's `color_theme`, the GTK `@import`), which `off` fills with your fallback.
4. `spectra-theming off`: every running app gets your colours back, then
   theming pauses (`on` resumes). `programs.spectra.theming.enable = false` and a
   switch: the includes and the pointer leave your configs, the activation runs
   `spectra-theming revert`, and the directory is gone.
5. Reloads re-read config only: kitty SIGUSR1, btop SIGUSR2, `tmux source-file`,
   `hyprctl eval`, a settings-portal signal (GTK); Obsidian and Vencord
   watch their copies themselves;
   signals go only to your own processes of that app.

## Targets

| Target | File | Kind | Reload | Back to yours |
|---|---|---|---|---|
| kitty | `kitty.conf` | `include` (a missing file is skipped) | SIGUSR1 | file removed, SIGUSR1 |
| btop | `btop.theme` | pointer (`color_theme`) | SIGUSR2 | your Stylix theme written in, SIGUSR2 |
| tmux | `tmux.conf` | include (`source-file -q`) | `tmux source-file` | your colours sourced, then removed |
| hyprland | `hyprland.lua` | runtime: `hyprctl eval`, again at every `configreloaded` (no config line needed; optional `pcall(dofile, …)`) | `hyprctl eval` | your colours applied, then removed (`hyprctl reload config-only` on a revert) |
| vesktop | `vesktop/spectra.theme.css` | include (copied to Vencord's themes folder, `vesktop.themes`, default `~/.config/vesktop/themes`) | none (Vencord watches its folder) | copy removed |
| fish | `fish.fish` | include (prompt hook) | none (hook, next prompt) | file removed, hook undoes |
| nvim | `nvim.lua` | include (loader) | none (loader watches the directory) | file removed, loader undoes |
| starship | `starship.toml` | include (fish hook, `STARSHIP_CONFIG`) | none (next prompt) | file removed, hook points back |
| qutebrowser | `qutebrowser.py` (`config.set` lines) | include (hook at the end of config.py, below) | none (the hook watches its folder) | file removed: the hook puts your values back |
| obsidian | `obsidian/spectra.css` | a CSS snippet, copied into each vault | none (Obsidian watches its snippets folder) | copy removed |
| gtk | `gtk.css` | pointer (`@import` at the end of your gtk-3.0/gtk-4.0 gtk.css; GTK warns on a missing import) | the settings portal: `reduced-motion` flipped and back, GTK 4.20+ re-parses its gtk.css (GTK 3: at app start) | your Stylix colours written in, re-read |
| zen | `zen.css` | include (the Zen loader, below) | none (the loader polls it every second) | file removed: the loader drops the sheet |
| zen-web | `zen-web.css` | include (the Zen loader; Catppuccin userstyles compiled by lessc, below) | none (the loader polls it) | file removed: the loader drops the sheet |
| vimium | `vimium.css` | include (the Zen loader: Vimium's hints, Vomnibar and HUD, below) | none (the loader polls it) | file removed: the loader drops the sheet (Vimium's look with your custom CSS) |
| signal | `signal.css` | include (the Electron loader in Signal's archive, below) | none (the loader watches the folder) | file removed: the loader removes the sheet (Signal's own look) |
| element | `element.css` | include (the Electron loader) | none | file removed: Element's own theme (your custom theme) |
| teams | `teams.css` (only the `spectra-mode` line) | include (the Electron loader in teams-for-linux, `teams.withLoader`) | none | file removed: Electron's "system" again (GTK 3's look at Teams' start) |
| prism | `prism/theme.json` | pointer (copied to Prism's themes folder as `Spectra`, `prism.themes`; your Nix picks it as `ApplicationTheme`) | none (patched Prism watches its theme folder; else at start) | your Stylix colours written in; a revert removes the copy |
| palette | `palette.yaml` (a base16 scheme, tinted-theming format, `variant` = the mode) and `palette.json` (the same, `version` 1) | include: for any other tool that reads a base16 scheme | none (tools read it when they want) | files removed |
| icons | `share/icons/hicolor/scalable/apps/<icon>.svg`: one per template an installed app ships (`share/icons/spectra-templates/<icon>.svg` in `$XDG_DATA_HOME` and `$XDG_DATA_DIRS`, the first wins; looked up at each pass; shell decision 187), plus the built-in `spectra-browser` | include: an icon theme, `<theming>/share` first in `XDG_DATA_DIRS` (Home Manager: `xdg.systemDirs.data` for login shells and the session, and the `spectra` unit prepends it itself at start; `systemctl --user restart spectra` after the switch, other apps next login); `icons.style` = `primary` (default) or `tonal` | none: Spectra's launcher, notifications and share picker follow the manifest at once, once the service was restarted after enabling (the hash in the URL), the browser extension's toolbar icon through its host; other launchers and docks look icons up again at their restart | files removed: the packaged icons |
| kvantum (experimental) | `kvantum/Spectra.kvconfig` and `kvantum/Spectra.svg`, copied to `~/.config/Kvantum/Spectra/` (`kvantum.dir`; only while `~/.config/Kvantum` exists) | pointer (Home Manager: `qt.kvantum.settings.General.theme = "Spectra"`) | none: Qt apps read it at their start (Kvantum has no watcher) | your Stylix colours written into the copies; a revert removes them and the folder |
| dconf (experimental) | none: dconf `org/gnome/desktop/interface` `color-scheme` (`prefer-dark`/`prefer-light`) and, with `icons.variants = { light; dark; }` (Home Manager: Stylix's `icons.light`/`icons.dark`), `icon-theme` | your keys, prior values in the manifest (`status` shows them); `[dconf] command` (Home Manager: the packaged dconf; needs `programs.dconf.enable`) | `dconf write` with the picker's slow pass; xdg-desktop-portal-gtk, GTK, Electron, Firefox follow | your value written back, or the key reset, while it still holds theming's |
| cursor (experimental, shell 194) | `share/icons/spectra-cursor-a/` and `-b/` (two slots: `manifest.hl` and `hyprcursors/<shape>.hlc` for hyprcursor, `cursors/<name>` XCursor at the size, 1.5× and 2×, `cursors_scalable/<shape>/` the SVGs, `index.theme`; the other names as links) and the link `share/icons/spectra-cursor` to the slot in use; dconf `cursor-theme` | the source's SVG cursors (`cursor.source`, a theme with `cursors_scalable/`: catppuccin-cursors, any flavour; Home Manager: Stylix's cursor) recoloured, look CK1: body the background (`base00`), outline the text (`base05`), spinner and help badge the accent (`primary`), the other badges their hue (`base08`, `base09`, `base0B`, `base0E`); Home Manager links the three names into `~/.local/share/icons` and sets `XCURSOR_THEME`/`HYPRCURSOR_THEME` to `spectra-cursor` | a render fills the slot not in use (never during the picker's preview, only a settled pick; same colours: nothing), moves the link, then `hyprctl setcursor spectra-cursor-<slot> <size>` (`cursor.hyprctl`) and dconf `cursor-theme` (GTK reloads on the new name); again at serve's start; X11 apps and Xwayland's root cursor at their restart | `hyprctl setcursor <cursor.fallback> <size>` (Home Manager: Stylix's name) first, then dconf's prior value back (same rules as the dconf target), then the files go |

Obsidian: which vaults get the snippet is chosen at runtime, no vault path in
your Nix:

```
spectra-theming obsidian list            # Obsidian's vaults (its obsidian.json); "on" = gets the snippet
spectra-theming obsidian add main        # by name as Obsidian lists it, or a folder
spectra-theming obsidian remove main
```

`add` remembers the vault in theming's directory (`obsidian-vaults.json`);
the service then keeps a copy of the file at
`<vault>/.obsidian/snippets/spectra.css` (the `snippets` folder is made if
missing) and rewrites it at every render. A real file, not a link: Obsidian
reloads a snippet when a file in its snippets folder changes, but never sees a
change behind a link (checked with Obsidian 1.15). No CLI or reload is needed.
The copy is in the manifest (`status` shows it): `off` removes it (`on` writes
it again), `remove` and a revert remove it and forget the vault, and it is
only ever rewritten or removed while it still holds what theming wrote; a file
of yours at that place, or a copy you edited, is never touched. The obsidian
target must be on (`apps = [ "obsidian" ]`). Vaults in your config:
`obsidian.vaults` (Nix) or `[obsidian] vaults` in theming.toml. Once per vault
switch the `spectra` snippet on (Settings → Appearance → CSS snippets);
Obsidian keeps that in its `appearance.json`, which theming only reads:
`status`, `obsidian add` and the service's log say which vault still has it
off. An enabled snippet that is gone stays listed in `appearance.json`,
harmless. A vault synced to other machines (Obsidian Sync, git) takes the copy
along. With Home Manager's `programs.obsidian` (its enabled vaults are the
default `obsidian.vaults`) a managed `appearance.json` is read-only: set the
vault's `settings.appearance.enabledCssSnippets = [ "spectra" ]` instead of the
toggle (only without `settings.cssSnippets`, which replaces that list).

Vesktop: the service keeps a copy of the file as `spectra.theme.css` in
Vencord's own themes folder (made if missing, never removed: Vencord watches
it while it runs), only when Vesktop's config folder exists. Vencord watches
that folder from Vesktop's start; a link of the folder to theming's (the
first design) kept watching whatever folder was there at the start, so a
Vesktop started before the link existed never saw a change. After switching
from that link, restart Vesktop once.

**Terminal colours:** fish, tmux and starship default to `colours = "ansi"`:
they name the terminal's palette (indices 0-15 and 16-21, the same base16
mapping as the kitty target), so kitty's live palette recolours everything
already printed, scrollback included, and their files barely change.
`colours = "truecolor"` keeps the hex version. fish has names for 0-15 only:
base09 → yellow, base0F → brwhite, base02 → brblack. btop stays hex (its themes
take hex only; `truecolor = false` maps to the fixed 256-colour cube, not the
palette) and redraws on SIGUSR2 anyway; nvim stays truecolor (Catppuccin needs
`termguicolors`; it redraws the whole screen).

**Terminal apps** (`programs.spectra.theming.terminalApps`, default all of
yazi, bat, delta, fzf, atuin, lsd): no target, nothing rendered. While theming
is on, Home Manager puts each app whose `programs.<app>` module is on onto the
terminal's palette, so kitty's live palette recolours it: Stylix's hex target
off (yazi, bat, fzf); yazi's preset theme plus bat's `base16-256` for code
previews; bat and delta `base16-256`; fzf `--color=16`; atuin the `spectra`
theme and lsd a colors.yaml from `palette/` (`@ansi_(n)` and 0-15). Theming
off: back to Stylix and your own settings at the switch. Not Home Manager:
delta `--syntax-theme=base16-256` on its command line (a gitconfig behind `GIT_CONFIG_GLOBAL` is not read by delta), fzf `--color=16` (`FZF_DEFAULT_OPTS`).

Your own: `settings.targets.<name> = { template; file; reload; kind; }`.
Templates are text with tinted-theming/Stylix tags: `{{base0D}}` (`#8aadf4`),
`{{base0D-hex}}`, `-hex-r`, `-rgb-r`, `-dec-r`, and Spectra's roles
(`{{primary}}`, `{{surfaceContainer}}` …), `{{scheme-name}}`, `{{mode}}`, and
Catppuccin's names as `{{ctp-surface0}}`, `{{ctp-mantle-hex}}` … (the zen-web
palette from base16; Catppuccin Macchiato exactly for the shipped scheme), so
a Catppuccin theme for an app becomes a template by its colour names. An
unknown tag is an error.

## Paths (a stable contract)

Every built-in target's file is `$XDG_STATE_HOME/spectra/theming/<file>`
(`~/.local/state/spectra/theming/<file>` when `XDG_STATE_HOME` is unset), with
the names in the table above. They change only with a new decision (a test
pins them). Home Manager gives each as a read-only value, so your Nix never
spells the path:

- `programs.spectra.theming.files.<target>.path`
- `programs.spectra.theming.files.<target>.includeLine`: the line for that app
  (null where there is none: starship, vesktop, obsidian, zen, signal,
  element, prism)
- `programs.spectra.theming.hyprland.includeLine` (= `files.hyprland.includeLine`)

E.g. a kitty or tmux built with wrapper modules (not `programs.kitty`/`tmux`):
`extraConfig = config.programs.spectra.theming.files.kitty.includeLine;`.

## Lines for configs Home Manager can't reach

With `programs.spectra.theming.apps`, the module adds btop's pointer, the kitty
and tmux includes when `programs.kitty`/`programs.tmux` are used, and
nixcord's `enabledThemes` for Vesktop (the service copies the theme into
Vencord's themes folder itself). Elsewhere, one line each,
after your own colours (all in `files.<target>.includeLine`; checked in kitty
0.50 and tmux 3.8, file there and missing):

- kitty: `include ~/.local/state/spectra/theming/kitty.conf` (a missing file is
  logged and skipped; not `globinclude`, which fails on an absolute path)
- tmux: `source-file -q ~/.local/state/spectra/theming/tmux.conf`
- Hyprland: **no line needed.** The service applies the colours with
  `hyprctl eval` and again whenever Hyprland reloads its config (it listens for
  `configreloaded` on Hyprland's event socket, and evaluates once when it first
  reaches Hyprland). Optional, to have them from Hyprland's first frame:
  `pcall(dofile, os.getenv("HOME") .. "/.local/state/spectra/theming/hyprland.lua")`
  in your hyprland.lua (`hyprland.includeLine`; `hyprland.inConfig = true` puts it
  in Spectra's `~/.config/spectra/hyprland.lua`). Needs the Lua config
  (`hyprctl eval` is Lua-only; `keyword` is refused there).
- fish (fish and starship): the hook `hooks/theming.fish` in your config.fish
  (Home Manager: added when `programs.fish` is on). Turn off Stylix's fish
  target (`stylix.targets.fish.enable = false`, Home Manager does it by default
  while kitty or fish is themed): its base16-fish writes palette escape codes
  into every new terminal, over kitty's live colours.
- Neovim: `hooks/nvim.lua` at the end of your init.lua; nixvim:
  `extraConfigLuaPost = builtins.readFile …/hooks/nvim.lua;` or the text inline
  (Home Manager's `programs.neovim`: added).
- starship: `targets.starship.template` = your starship.toml with
  `palette = "spectra"` and the table of `src/templates/starship.toml` (Home
  Manager builds it from `programs.starship.settings`).
- qutebrowser: `config.source("<package>/hooks/qutebrowser.py")` at the end of
  your config.py (`files.qutebrowser.includeLine`; Home Manager: added when
  `programs.qutebrowser` is on), after your colours (Stylix, `catppuccin.setup`).
- GTK (last line of gtk-3.0/gtk.css and gtk-4.0/gtk.css): `@import url("file:///home/<you>/.local/state/spectra/theming/gtk.css");`

## Hook targets (fish, nvim, starship, qutebrowser)

The app reads Spectra's file through a small hook that also undoes it, so
nothing is signalled and nothing your config owns is touched:
- fish: before each prompt the hook sources `fish.fish` when it changed
  (globals only, your values kept in memory) and runs its undo when it is gone.
- starship: the same hook points `STARSHIP_CONFIG` (a shell global) at
  `starship.toml` while it exists, then back to yours.
- nvim: the loader watches the theming directory (inotify via `vim.uv.new_fs_event`; the nearest parent while it is missing). With Catppuccin it sets
  colour overrides compiled into nvim's temp dir (your Catppuccin cache is
  never written) and keeps your options to put back; otherwise mini.base16.
- qutebrowser: the hook (`hooks/qutebrowser.py`) reads the file's
  `config.set` lines (it never runs the file) and sets them in memory only
  (never autoconfig.yml), keeping your value of each key the first time; a
  thread polls the file every 300 ms and wakes Qt only on a change. Gone: your
  values back (unset where you had none). A re-read config.py (`:config-source`)
  becomes your new values. No IPC: a command sent to qutebrowser raises its
  window, and with none running it starts one. `preferred_color_scheme` (from
  Spectra's mode) applies at the next start; `webpage.darkmode` is left to you.
`off` deletes the files; running shells and editors are back on your colours
at their next prompt / at once. A switch with theming off drops the
hooks from new shells and editors; running ones keep the hook, which finds no
file and stays idle.

## GTK

- **GTK 4 and libadwaita: live.** GTK 4.20+ re-parses your gtk.css (and so
  re-reads its `@import`) whenever a `prefers-*` setting changes. The service
  is an xdg-desktop-portal Settings backend: after each gtk.css change it sends
  `org.freedesktop.appearance` `reduced-motion` flipped and back (invisible),
  and while the target is live it says `color-scheme` (light/dark from
  Spectra's mode) and `accent-color`. NixOS: `programs.spectra.theming.portal.enable = true`
  (puts `spectra` first for Settings in portals.conf; next login). The portal
  saves nothing and never touches dconf: with the service stopped the portal
  answers from xdg-desktop-portal-gtk (your dconf) again, unless
  `programs.spectra.theming.portal.activation = true` (experimental, 132):
  then D-Bus starts `spectra-theming portal`, which says the last light/dark
  and accent from what `serve` left (gtk.css and the manifest; nothing while
  `off`) until `serve` takes its name back, and ends at a revert.
- **Apps that read dconf, not the portal** (GTK 3's GSettings, the gtk portal
  backend itself): the `dconf` target above (experimental) writes
  `color-scheme` and the icon variant there. Dark Reader's "follow system"
  then follows too.
- **Qt and Kvantum: at app start** (133, `kvantum`, experimental): a
  Kvantum theme `Spectra` from the live colours (Stylix's `Base16Kvantum`
  templates, the highlight on the primary), copied to
  `~/.config/Kvantum/Spectra/` because Kvantum looks for themes only in
  `~/.config/Kvantum`, `~/.themes` and its package. Home Manager names it in
  kvantum.kvconfig over Stylix's (`qt.kvantum`); Stylix's qt target stays
  (style, platform theme, fonts, icons). Kvantum has no file watcher: Qt apps
  started after a change get it, running ones keep theirs. A pointer: `off`
  leaves your Stylix colours in the copy, a revert removes the folder; a
  copy you changed is left. Checked: a fresh Qt 6 app (offscreen,
  `QT_STYLE_OVERRIDE=kvantum`) took the light and the dark palette. qt6ct
  watches its own folder, but its config is Home Manager's and has no include.
- **GTK 3: at app start.** GTK 3 reads your gtk.css once and has no re-parse;
  on Wayland it takes the theme from dconf, not the portal (unless
  `GTK_USE_PORTAL=1`). Decision 116 lists what live GTK 3 would take.
- Checked off-screen: GTK 4 and libadwaita probes under a headless weston, a
  private bus and xdg-desktop-portal 1.22 recoloured on a theme change, went
  light with the mode, and came back to the Stylix colours on `off`.

## Zen

`zen/loader.js` is a small privileged script Zen runs at start (autoconfig):
it registers `zen.css` as a user style sheet (browser windows, about: pages,
web pages), re-registers it when the file changes and drops it when the file is
gone. It touches no prefs, no profile and no network. `zen.css` defines
`--spectra-base00`…`0F` and `--spectra-<role>` everywhere, and Stylix's Zen
rules with Spectra's colours, nested under `:root:not(#spectra)`: that
specificity beats the same rules in userChrome/userContent (sheet-service user
sheets come before them, and a cascade layer did not win in Zen 1.24), and a user
`!important` beats Zen's own and its inline workspace colours
(`--zen-primary-color` on a workspace switch).

Spectra's mode wins over Zen's own scheme (`zen.view.window.scheme`, or the
system's): Zen's and Firefox's colours are `light-dark()` pairs picked by
`color-scheme`, and popups and about: pages pick the browser's scheme, not the
window's. So zen.css pins `color-scheme` to Spectra's mode on the window, the
toolbox, the urlbar, menus and arrow panels and every about: page, and sets
each surface with its text from the same roles (about: text, headings, links,
cards, borders, buttons; menu and panel surface/text/border; the selected
urlbar result in primary/onPrimary; the current settings nav item in
primaryContainer/onPrimaryContainer). Zen's workspace code also writes a
space's own scheme inline (`--toolbar-color-scheme`, which the library,
Glance, the status panel and the selected tab draw in) and gives each card in
the library's Spaces view its space's gradient, text and scheme: zen.css pins
both to Spectra's mode and colours (cards in base01), so the library's icons,
history and boosts follow too; the boost editor window gets its surfaces and
text from the same roles.

A frame's `prefers-color-scheme` follows its `<iframe>`'s `color-scheme`, so
with Spectra's mode dark a webmail's message frame would see dark too and a
newsletter's own dark CSS would fire. `[zen] light_frames` (default
`[]`) adds one `@-moz-document` block to zen.css that keeps the frames of
those domains light: the page follows the theme, the mail looks as designed
(`tools/zen-theming-test/light-frames.sh`). For Proton Mail with the zen-web
`proton` style that is `web.mail = "theme"` (the default; below), which does it
itself; don't combine `light_frames` with `web.mail = "filter"`.

Zen reads autoconfig from the folder of its real binary, the *unwrapped*
package; zen-browser-flake's `extraPrefs`/`extraPrefsFiles` go into the wrapper
and never run. So the loader goes in with `withLoader` (it also turns off the
autoconfig sandbox, needed to register a sheet; it conflicts with the flake's
Sine mods, which claim autoconfig too):

```nix
programs.spectra.theming.apps = [ "zen" ];
programs.zen-browser.unwrappedPackage = config.programs.spectra.theming.zen.withLoader
  (inputs.zen-browser.packages.${pkgs.stdenv.hostPlatform.system}.beta-unwrapped.override {
    inherit (config.programs.zen-browser) policies enablePrivateDesktopEntry;
  });
```

`withLoader` returns the package unchanged while `zen` is off, so turning
theming off removes the script with the next switch. Your own userChrome rules
follow with `var(--spectra-base0D, <your colour>)`.

Web pages' own light/dark (`prefers-color-scheme`) follows Spectra's mode: the
loader reads the `spectra-mode` line of zen.css or zen-web.css and sets
`layout.css.prefers-color-scheme.content-override` on the pref's default branch
(never saved; a value of your own wins; without the files the default, the
system's scheme, is back). Check: `tools/zen-theming-test/scheme.sh`.
Extensions' own pages do not get it (they follow the system scheme, the
portal's): `tools/zen-theming-test/extension-scheme.sh`.

Check: `env -u WAYLAND_DISPLAY -u DISPLAY -u HYPRLAND_INSTANCE_SIGNATURE nix develop -c dbus-run-session -- tools/zen-theming-test/run.sh`
(a headless Zen with a throwaway profile; its contrast audits measure every
visible text and icon of the settings panes, about:addons, the app menu, a tab
and a page context menu and the urlbar, light and dark Spectra over Zen dark
and light, against WCAG 4.5:1 / 3:1; `ZEN_TEST_SHOTS=<dir>` keeps the
screenshots, popups as swatches since no snapshot draws them).

### Web pages: `zen-web` (instead of Stylus)

The [Catppuccin userstyles](https://github.com/catppuccin/userstyles) (MIT)
for the sites you list, compiled with Spectra's colours and loaded by the same
loader as a second user sheet, `zen-web.css`. It reaches every page, but each
style keeps its own `@-moz-document` rule, so it only styles its site. The
colours are Catppuccin's 26 names made from the 16 base16 colours (the nvim
target's mapping; the shipped scheme is exactly Macchiato); a light Spectra
theme compiles them as Latte. Filters (icons recoloured by `filter:`) are an
SVG flood of the exact colour instead of Catppuccin's approximations.

```nix
programs.spectra.theming.apps = [ "zen" "zen-web" ];
programs.spectra.theming.settings.web = {
  styles = [ "proton" ];          # folders of catppuccin/userstyles' styles/
  accent = "blue";                # default; a Catppuccin colour name
  options.github.zen = "1";       # a style's own @var, as in Stylus
};
```

The module sets `web.userstyles` (a pinned copy, `nix/userstyles.nix`) and
`web.lessc` (nixpkgs' lessc, run by the service on every theme change; ~0.1 s
a style). What differs from Stylus:
- every declaration gets `!important`: a user sheet's normal rules lose to
  any rule of the page (Stylus adds an author sheet last); so these styles win
  a little more than in Stylus, also over the page's inline styles;
- `@import`s are dropped (17 styles import Catppuccin's code-highlight CSS
  from a CDN: their code blocks keep the site's colours); the sheet loads
  nothing;
- the styles' options are fixed in your config, not in a Stylus popup;
- Proton Mail's message bodies follow too (`web.mail`; Catppuccin's style
  leaves them light, as sent). Proton writes each mail into an `about:blank`
  iframe with `document.write`, which gives it the page's URL, so the style's
  own sites rule reaches it; Spectra adds rules under Proton's `#proton-root`
  only. `theme` (default): the mail as designed (its frame is a light scheme,
  so its own dark-mode CSS never fires), Spectra's background and text only
  where the mail sets none; `filter`: every mail's colours mapped onto
  Spectra's by an SVG colour matrix (white → background, black → text, hues
  kept; images turned back, so they show toned between the two), like Dark
  Reader's filter mode; `original`: as sent.

- `nixos-search` (search.nixos.org, 191): Catppuccin sets the site's colour
  variables; Spectra adds the leftovers of the site's light base (inline code,
  `pre`, inputs, alerts, navbar links, the "show more" bar, selected and hovered
  items), under the style's own `@-moz-document`, so a light theme shows no
  original colour either. Nothing to configure: `styles = [ "nixos-search" ];`.

One style is built in, not a Catppuccin one: `spectra-docs` (147) sets the
colour-role variables of Spectra's docs site (`spectra-org.github.io`, and a
local preview on `127.0.0.1`/`localhost` or a file) from theme.json, so the
docs recolour with your desktop. It is plain CSS (no lessc) and only touches
a page whose root carries `data-spectra-docs`:
`styles = [ "proton" "spectra-docs" ];`.

Turn the same styles off in Stylus (or Stylus itself); exclude the sites in
Dark Reader as you did for Stylus. Off: `spectra-theming off` deletes
`zen-web.css`, the loader drops the sheet within a second; theming off
removes it with the rest. After bumping the pin:
`SPECTRA_USERSTYLES=<checkout> cargo test -p spectra-theming every_style -- --ignored`
(all 136 compile in both modes). Check: `tools/zen-theming-test/web.sh` (as
run.sh: a local page for spectra.test gets the colours from `serve`, follows
a theme change, loses them on `off`; other.test stays untouched).

### Vimium: `vimium`

The loader's third sheet, `vimium.css`: Vimium's link hints (in every page)
and its Vomnibar and HUD (Vimium's own `moz-extension://` pages in iframes,
which user sheets reach too) in Spectra's colours, `color-scheme` from the
theme's mode. Vimium injects its CSS and your `userDefinedLinkHintCss` as
author sheets, so the sheet's `!important` wins over both; Vimium's settings
are never written, and your custom CSS is the look again once the file is
gone. Colours only: fonts, sizes and radius stay Vimium's (or yours). The help
dialog and the options page are not styled.

```nix
programs.spectra.theming.apps = [ "zen" "vimium" ];
```

Check: `tools/zen-theming-test/vimium.sh` (as run.sh, plus the real Vimium
XPI: presses `f` and `o` over Marionette and reads the hint and the Vomnibar
with your-CSS stand-ins on top, through serve, a theme change to light, `off`).

## Signal and Element (Electron)

Neither app has a hook for outside CSS, so a small loader goes into the app's
own `app.asar` at build time (`spectra-theming electron`: the loader, a new
main that runs it and then the app's main, and package.json pointing at it;
every other file stays where it was, the rest of the package is linked, no
rebuild). In Electron's main process it inserts `<target>.css` into every
page (`webContents.insertCSS`, again after each navigation) and swaps it when
the file changes (inotify on theming's folder; a 2 s poll while the folder is
missing). Without the file nothing is inserted: the app's own look (your
Catppuccin build of Signal, your custom Element theme). Runtime only: nothing
in the app's profile. No `--remote-debugging` (rejected in 116).

- `signal.css`: CalfMoon's Catppuccin theme for Signal (MIT) with its
  colours named (`ctp-` tags), every selector under `:root` (inserted sheets
  come before the page's own, so a build with the same rules built in would
  win a tie). Its rules only cover surfaces, as the theme did; Signal's own
  text and accent colours stay.
- `element.css`: Element's custom-theme variables (set inline on <body> by
  Element) and Compound's tokens from base16, as a Stylix custom theme maps
  them, all `!important`.
- `teams.css`: no colours, only the `spectra-mode` line: Electron reads no
  settings portal on Linux (measured, 134; its "system" is GTK 3's look at
  start), so the loader's `nativeTheme.themeSource` is the only live route.
  teams-for-linux hands it to Teams' own theme with
  `appearance.followSystemTheme = true` in its config.json.

Nix: `programs.spectra.theming.signal.withLoader <signal package>` (your
patched build too); Element under `programs.element-desktop` gets it
automatically (`element.withLoader` for others); `teams.withLoader <teams-for-linux>`. All return the package
unchanged while the target is off. Every loader is `<target>.withLoader`
(`zen`, `signal`, `element`, `teams`, `prism`); `programs.spectra.theming.wrap
"<target>" pkg` picks the target's loader by name (e.g. `theming.wrap "signal"
pkgs.signal-desktop`) and returns `pkg` unchanged when the target is off, has
no loader or is unknown. Check: `tools/electron-theming-test/run.sh`
(a throwaway copy of the app, no network: own look → file → changed → deleted
→ folder made again, and a rendered target overriding the build's own rules).

## Prism Launcher

Prism reads custom themes (`themes/<name>/theme.json`; palette and log
colours, the stylesheet optional) when it starts and when picked again in its
settings; it never watches them, and its "System" theme keeps the palette it
started with (no kdeglobals/qt6ct route). So: the service copies `prism/theme.json`
(the Catppuccin Prism theme's colours, named) into Prism's themes folder as
`Spectra/theme.json` while the folder exists (a copy, as for Vesktop:
recorded in the manifest, rewritten only while it holds what theming wrote).
A pointer: your Nix sets `ApplicationTheme=Spectra`, so `off` writes your
Stylix colours into the copy instead of removing it; a revert removes it (and
the empty `resources` folder Prism makes in it). Live needs
`programs.spectra.theming.prism.withLoader pkgs.prismlauncher`: a
50-line patch (`prism/live-themes.patch`, upstreamable) that watches the
themes folder and re-applies the current theme when its files change. It
applies to Prism 12 only (11 has no `QDirListing`: Prism 11 needs theming v0.5.5's patch). It
rebuilds Prism from source; without it the colours apply at Prism's next
start. Check: `tools/prism-theming-test/run.sh <package> patched|plain`.

## Run

`nix build .#spectra-theming`; `spectra-theming status` shows what is written.
Checks: `cargo test -p spectra-theming -p spectra-theming-core` (a revert test per
target and a whole-home snapshot test).

## Files

- `crates/theming-core/`: config, targets and templates, render engine, manifest, paths, Obsidian vault list, icons, palette, web userstyles.
- `crates/theming-service/`: the `spectra-theming` binary: `serve.rs`, `engine/`, `out.rs` (the only writer), `reload.rs`, `portal/` (gtk), `hyprland.rs`, `obsidian.rs`, `electron.rs`, `web/`, `cli.rs`.
- `zen/`, `electron/`, `prism/`, `hooks/`, `palette/`: what the targets install into other apps.
- `nix/`: `package.nix`; `home/` (home-manager, 142: `default.nix` imports; `apps.nix` the targets, unit and revert on disable, `fallback.nix` the Stylix fallbacks, `starship.nix`, `integrations.nix` the includes and pointers in configs Home Manager writes, `files.nix` the paths as options, `stylix.nix` `stylixTargetsOff`, `wrappers.nix` Zen, Signal, Element, Prism package wrappers, `terminal.nix` `terminalApps`, `live.nix` dconf and the activatable portal, `cursor.nix` the cursor target's Stylix defaults, links and env); `nixos/portal.nix`; `stylix-map.nix` (the polarity mapping), `files.nix` (the paths), `electron.nix`, `prism.nix`, `userstyles.nix`.
- `tools/zen-theming-test/`, `tools/electron-theming-test/`, `tools/prism-theming-test/`: isolated checks of the Zen, Electron and Prism targets.

## Licence
GPL-3.0-only. Some templates derive from MIT code (Stylix, Catppuccin, tinted-theming): their notices are in `THIRD_PARTY.md` at the repo root.
