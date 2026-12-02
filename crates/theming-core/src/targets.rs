//! What a target is and the built-in ones. Every target's file lives in
//! theming's own directory; how an app reaches it decides the revert:
//! - `Include`: the app reads it as an optional extra after its own colours
//!   (a missing file means your colours);
//! - `Pointer`: the app's config names it as its theme (a missing file would
//!   mean the app's built-in default), so `off` leaves your fallback in it.
//!
//! Persisting apps (116 rule 5), per built-in:
//! - kitty: SIGUSR1 re-reads kitty.conf; nothing is saved.
//! - btop: SIGUSR2 re-reads btop.conf and the theme; btop saves btop.conf on
//!   exit only when it is writable (a Home Manager link is not), and theming
//!   never sets `color_theme` itself.
//! - tmux: `source-file` sets options in the server's memory only; `off`
//!   sources the fallback before deleting.
//! - hyprland: `hyprctl eval` changes the running config only; `off` applies
//!   the fallback, a config reload re-reads yours.
//! - vesktop: the service copies the file into Vencord's themes folder,
//!   which Vencord watches (a link to our folder kept a watch on whatever
//!   folder was there at Vesktop's start); which themes are on is in its
//!   settings, set by your Nix, never by theming.
//! - fish: the prompt hook sets globals only (a universal would be saved in
//!   fish_variables) and keeps your values in memory to put them back.
//! - nvim: the hook keeps your colorscheme's options in memory; Catppuccin
//!   compiles the overrides into nvim's own temp dir, never its cache.
//! - starship: the fish hook points `STARSHIP_CONFIG` (a shell global) at the
//!   file while it exists; your starship.toml is never touched.
//! - obsidian: which snippets are on is in each vault's appearance.json,
//!   switched by you in Obsidian, never by theming (`obsidian.rs`).
//! - gtk: GTK 4.20+ re-reads an `@import` when a `prefers-*` setting flips;
//!   the service's settings portal pulses one (runtime only, nothing saved).
//!   A pointer because GTK warns on a missing import: `off` leaves your
//!   colours in it.
//! - zen, zen-web, vimium: the loader (zen) polls the files and holds
//!   them as runtime sheets only; no prefs, nothing in the profile, nothing
//!   in Stylus, Dark Reader or Vimium's settings.
//! - signal, element, teams: the Electron loader added to the app's archive at
//!   build time inserts the file into its pages (runtime only) and removes
//!   it when the file goes; nothing in the app's profile.
//! - prism: the service copies theme.json into Prism's themes folder as the
//!   `Spectra` theme. A pointer: your Nix names it as Prism's theme
//!   (`ApplicationTheme`, a setting theming never writes), so `off` leaves
//!   your fallback in the copy; only a revert removes it. Prism reads it at
//!   start, or live with the patch (`programs.spectra.theming.prism.withLoader`).
//! - qutebrowser: the hook sets the values in memory only (never autoconfig.yml)
//!   and keeps yours to put back; no IPC (a command over it raises the window).

use std::path::PathBuf;

mod obsidian;
#[cfg(test)]
mod signal_tests;
#[cfg(test)]
mod vesktop_tests;

use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    #[default]
    Include,
    Pointer,
}

/// How a running app gets its colours back at `off`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Restore {
    /// Delete the file, then reload: the app re-reads its own config.
    Reread,
    /// Write the fallback, reload, then delete: the app keeps what it was
    /// told last (tmux options, Hyprland's running config).
    Apply,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Signal {
    Usr1,
    Usr2,
}

/// `{file}` in a command is the target's file (absolute).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Reload {
    None,
    /// To this user's processes with one of these names (`/proc/<pid>/comm`).
    Signal {
        comm: Vec<String>,
        signal: Signal,
    },
    Command(Vec<String>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    pub name: String,
    /// Relative to theming's directory (`vesktop/spectra.theme.css`).
    pub file: String,
    pub kind: Kind,
    pub restore: Restore,
    pub template: String,
    pub reload: Reload,
    /// Used by `revert` when there is no fallback (the config is gone).
    pub revert_reload: Option<Reload>,
    /// The file `off` writes back: your Stylix colours for this app.
    pub fallback: Option<PathBuf>,
    /// zen-web: compiled from Catppuccin userstyles instead of `template`.
    pub web: Option<crate::web::Spec>,
}

fn strs(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

/// The built-in template targets; `zen-web` (`crate::web`) is built in too,
/// but compiled from userstyles, not rendered from a template.
pub const BUILTIN: [&str; 17] = [
    "kitty",
    "btop",
    "tmux",
    "hyprland",
    "vesktop",
    "fish",
    "nvim",
    "starship",
    "obsidian",
    "gtk",
    "zen",
    "signal",
    "element",
    "teams",
    "prism",
    "vimium",
    "qutebrowser",
];

/// Prism Launcher's theme: copied into its themes folder as the `Spectra`
/// theme (`<themes>/Spectra/theme.json`).
pub const PRISM_FILE: &str = "prism/theme.json";
pub const PRISM_THEME: &str = "Spectra";

/// Targets whose update costs more than a moment (zen-web: lessc per style;
/// gtk: every GTK 4 app re-parses its CSS): during the picker's preview they
/// wait longer, or for the pick (`preview = "fast"`). dconf: every GTK app
/// restyles on a scheme or icon theme change.
pub const SLOW: [&str; 3] = ["zen-web", "gtk", "dconf"];

pub fn slow(name: &str) -> bool {
    SLOW.contains(&name)
}

pub fn builtin(name: &str) -> Option<Target> {
    let t = |file: &str, kind, restore, template: &str, reload, revert_reload| Target {
        name: name.into(),
        file: file.into(),
        kind,
        restore,
        template: template.into(),
        reload,
        revert_reload,
        fallback: None,
        web: None,
    };
    Some(match name {
        "kitty" => t(
            "kitty.conf",
            Kind::Include,
            Restore::Reread,
            include_str!("templates/kitty.conf"),
            Reload::Signal {
                comm: strs(&["kitty", ".kitty-wrapped"]),
                signal: Signal::Usr1,
            },
            None,
        ),
        "btop" => t(
            "btop.theme",
            Kind::Pointer,
            Restore::Reread,
            include_str!("templates/btop.theme"),
            Reload::Signal {
                comm: strs(&["btop", ".btop-wrapped"]),
                signal: Signal::Usr2,
            },
            None,
        ),
        "tmux" => t(
            "tmux.conf",
            Kind::Include,
            Restore::Apply,
            include_str!("templates/tmux.conf"),
            Reload::Command(strs(&["tmux", "source-file", "-q", "{file}"])),
            None,
        ),
        "hyprland" => t(
            "hyprland.lua",
            Kind::Include,
            Restore::Apply,
            include_str!("templates/hyprland.lua"),
            Reload::Command(strs(&["hyprctl", "eval", "dofile(\"{file}\")"])),
            Some(Reload::Command(strs(&["hyprctl", "reload", "config-only"]))),
        ),
        "vesktop" => t(
            "vesktop/spectra.theme.css",
            Kind::Include,
            Restore::Reread,
            include_str!("templates/vesktop.css"),
            Reload::None,
            None,
        ),
        // The three below are read by a hook in the app (hooks),
        // which also undoes them when the file is gone: nothing to signal.
        "fish" => t(
            "fish.fish",
            Kind::Include,
            Restore::Reread,
            include_str!("templates/fish.fish"),
            Reload::None,
            None,
        ),
        "nvim" => t(
            "nvim.lua",
            Kind::Include,
            Restore::Reread,
            include_str!("templates/nvim.lua"),
            Reload::None,
            None,
        ),
        "starship" => t(
            "starship.toml",
            Kind::Include,
            Restore::Reread,
            include_str!("templates/starship.toml"),
            Reload::None,
            None,
        ),
        "obsidian" => t(
            obsidian::FILE,
            Kind::Pointer,
            Restore::Reread,
            include_str!("templates/obsidian.css"),
            Reload::None,
            None,
        ),
        "gtk" => t(
            "gtk.css",
            Kind::Pointer,
            Restore::Reread,
            include_str!("templates/gtk.css"),
            Reload::None,
            None,
        ),
        "zen" => t(
            "zen.css",
            Kind::Include,
            Restore::Reread,
            include_str!("templates/zen.css"),
            Reload::None,
            None,
        ),
        "vimium" => t(
            "vimium.css",
            Kind::Include,
            Restore::Reread,
            include_str!("templates/vimium.css"),
            Reload::None,
            None,
        ),
        // Read by the Electron loader in the app (electron),
        // which follows the file and drops it when it is gone.
        "signal" => t(
            "signal.css",
            Kind::Include,
            Restore::Reread,
            include_str!("templates/signal.css"),
            Reload::None,
            None,
        ),
        "element" => t(
            "element.css",
            Kind::Include,
            Restore::Reread,
            include_str!("templates/element.css"),
            Reload::None,
            None,
        ),
        "teams" => t(
            "teams.css",
            Kind::Include,
            Restore::Reread,
            include_str!("templates/teams.css"),
            Reload::None,
            None,
        ),
        "prism" => t(
            PRISM_FILE,
            Kind::Pointer,
            Restore::Reread,
            include_str!("templates/prism.json"),
            Reload::None,
            None,
        ),
        // Read by the hook at the end of config.py (hooks), which
        // polls the file and puts your values back when it is gone.
        "qutebrowser" => t(
            "qutebrowser.py",
            Kind::Include,
            Restore::Reread,
            include_str!("templates/qutebrowser.py"),
            Reload::None,
            None,
        ),
        // Its styles come from the config (`Config::targets`).
        crate::web::TARGET => t(
            crate::web::FILE,
            Kind::Include,
            Restore::Reread,
            "",
            Reload::None,
            None,
        ),
        _ => return None,
    })
}

/// The terminal targets' palette-index version (`colours = "ansi"`, their
/// default): text they print follows the terminal's live palette, so old
/// prompts and scrollback recolour too. btop (hex themes only) and nvim
/// (Catppuccin needs truecolor; it redraws the whole screen anyway) have none.
pub fn ansi_template(name: &str) -> Option<&'static str> {
    Some(match name {
        "fish" => include_str!("templates/fish.ansi.fish"),
        "tmux" => include_str!("templates/tmux.ansi.conf"),
        "starship" => include_str!("templates/starship.ansi.toml"),
        _ => return None,
    })
}

/// A file name inside theming's directory: relative, no `..`, at most one
/// directory deep; or an icon in the icon theme (`icons::is_file`).
pub fn valid_file(f: &str) -> bool {
    if crate::icons::is_file(f) {
        return true;
    }
    let parts: Vec<&str> = f.split('/').collect();
    !f.is_empty()
        && parts.len() <= 2
        && parts
            .iter()
            .all(|p| !p.is_empty() && *p != "." && *p != ".." && !p.starts_with('.'))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::render;

    #[test]
    fn every_builtin_renders_from_a_spectra_theme() {
        let t = spectra_theme_file::ThemeFile::parse(
            &serde_json::json!({
                "version": 1,
                "colours": serde_json::from_str::<serde_json::Value>(
                    include_str!("../../../schemes/catppuccin-macchiato.json")
                ).unwrap(),
            })
            .to_string(),
        )
        .unwrap();
        for n in BUILTIN {
            let b = builtin(n).unwrap();
            assert!(valid_file(&b.file), "{n}");
            let out = render(&b.template, &t).unwrap_or_else(|e| panic!("{n}: {e}"));
            // Signal's and Prism's Catppuccin themes and Stylix's qutebrowser
            // mapping use no blue: their surface, qutebrowser's green; teams
            // only the mode.
            let want = match n {
                "signal" | "prism" => "363a4f",
                "qutebrowser" => "a6da95",
                "teams" => "spectra-mode: dark",
                _ => "8aadf4",
            };
            assert!(out.contains(want), "{n}: has {want}");
        }
        assert!(builtin("nope").is_none());
        for n in ["fish", "tmux", "starship"] {
            let out = render(ansi_template(n).unwrap(), &t).unwrap_or_else(|e| panic!("{n}: {e}"));
            assert!(
                !out.lines()
                    .filter(|l| !l.starts_with('#'))
                    .any(|l| l.contains('#')),
                "{n}: no hex colour"
            );
        }
        assert!(ansi_template("btop").is_none() && ansi_template("nvim").is_none());
    }

    /// The Catppuccin-derived templates give Catppuccin Macchiato's exact
    /// colours with the shipped scheme (what Signal and Prism showed before).
    #[test]
    fn catppuccin_templates_match_macchiato() {
        let t = spectra_theme_file::ThemeFile::parse(
            &serde_json::json!({
                "version": 1,
                "base16": serde_json::from_str::<serde_json::Value>(
                    include_str!("../../../schemes/catppuccin-macchiato.base16.json")
                ).unwrap(),
            })
            .to_string(),
        )
        .unwrap();
        let prism = render(&builtin("prism").unwrap().template, &t).unwrap();
        let v: serde_json::Value = serde_json::from_str(&prism).expect("valid JSON");
        assert_eq!(v["name"], PRISM_THEME);
        assert_eq!(v["colors"]["Base"], "#1e2030");
        assert_eq!(v["colors"]["Highlight"], "#b7bdf8");
        assert_eq!(v["colors"]["fadeColor"], "#6e738d");
        let signal = render(&builtin("signal").unwrap().template, &t).unwrap();
        assert!(
            signal
                .contains(":root .dark-theme .NavTabs {\n  background-color: #1e2030 !important;")
        );
        assert!(signal.contains("#5b6078") && !signal.contains("{{"));
    }

    /// The qutebrowser hook reads only `config.set("key", "value")` lines
    /// (it never runs the file); the mode follows Spectra's.
    #[test]
    fn qutebrowser_is_plain_config_set_lines() {
        let t = spectra_theme_file::ThemeFile::parse(
            &serde_json::json!({
                "version": 1,
                "mode": "light",
                "base16": serde_json::from_str::<serde_json::Value>(
                    include_str!("../../../schemes/catppuccin-macchiato.base16.json")
                ).unwrap(),
            })
            .to_string(),
        )
        .unwrap();
        let out = render(&builtin("qutebrowser").unwrap().template, &t).unwrap();
        let mut keys = Vec::new();
        for line in out.lines().filter(|l| !l.starts_with('#')) {
            let inner = line
                .strip_prefix("config.set(\"")
                .and_then(|l| l.strip_suffix("\")"))
                .unwrap_or_else(|| panic!("not a config.set line: {line:?}"));
            let (key, value) = inner.split_once("\", \"").expect("two strings");
            assert!(!value.contains('"') && !value.is_empty(), "{line}");
            keys.push(key);
        }
        assert!(keys.len() > 90 && keys.contains(&"colors.tabs.selected.odd.bg"));
        assert!(out.contains("config.set(\"colors.webpage.preferred_color_scheme\", \"light\")"));
        assert!(out.contains("config.set(\"colors.statusbar.normal.bg\", \"#24273a\")"));
    }

    /// The Zen loader sets web pages' `prefers-color-scheme` from this line.
    #[test]
    fn zen_says_its_mode_on_the_first_line() {
        let css = builtin("zen").unwrap().template;
        assert!(css.starts_with("/* spectra-mode: {{mode}} */\n"));
    }

    /// Zen's library (Spaces, History, Boosts) draws in `--toolbar-color-scheme`
    /// and gives each space card its space's gradient and scheme inline: both
    /// follow Spectra's mode, so a light Spectra over a dark space has no dark
    /// card or dark-scheme icons (`tools/zen-theming-test/run.sh` audits it).
    #[test]
    fn zen_library_follows_the_mode() {
        let css = builtin("zen").unwrap().template;
        assert!(css.contains("    --toolbar-color-scheme: {{mode}} !important;\n"));
        let card = css
            .split("    .zen-library-space {\n")
            .nth(1)
            .expect("a card rule");
        let card = &card[..card.find("\n    }").unwrap()];
        for decl in [
            "color-scheme: {{mode}} !important;",
            "--zen-main-browser-background: {{base01}} !important;",
            "--toolbox-textcolor: {{base05}} !important;",
        ] {
            assert!(card.contains(decl), "{decl}");
        }
        assert!(css.contains("#zenBoostWindow:not(#spectra) {"));
    }

    /// Vimium's Vomnibar frame covers the page below the bar: Firefox paints a
    /// frame opaque when its document's colour scheme differs from the
    /// embedder's, so the sheet sets colours, never `color-scheme`.
    #[test]
    fn vimium_never_sets_a_colour_scheme() {
        let css = builtin("vimium").unwrap().template;
        assert!(!css.contains("color-scheme:") && !css.contains("{{mode}}"));
        assert!(css.contains(":root,\n  body {\n    background: transparent !important;"));
        // Custom CSS paints the list: every row needs its own background.
        assert!(
            css.contains("  #vomnibar ul,\n  #vomnibar li {\n    background: {{surfaceContainer}}")
        );
    }

    /// The terminal apps' static themes (`palette`, set by the
    /// Home Manager module) name palette indices only, the 16 colours plus
    /// the kitty target's 16-21, so kitty's live palette recolours them.
    #[test]
    fn palette_themes_name_only_palette_indices() {
        let files = [
            ("atuin", include_str!("../../../palette/atuin.toml")),
            ("lsd", include_str!("../../../palette/lsd-colors.yaml")),
        ];
        let kitty: Vec<u8> = ["00", "01", "02", "03", "04", "05", "06", "07"]
            .iter()
            .chain(&["08", "09", "0A", "0B", "0C", "0D", "0E", "0F"])
            .filter_map(|b| crate::render::ansi(&format!("base{b}")))
            .collect();
        for (name, text) in files {
            let mut seen = 0;
            for line in text.lines().filter(|l| !l.trim_start().starts_with('#')) {
                assert!(!line.contains('#'), "{name}: a hex colour in {line:?}");
                let value = line.split([':', '=']).nth(1).map(str::trim).unwrap_or("");
                let value = value
                    .trim_matches('"')
                    .trim_start_matches("@ansi_(")
                    .trim_end_matches(')');
                if let Ok(i) = value.parse::<u8>() {
                    assert!(kitty.contains(&i), "{name}: {i} is not a palette index");
                    seen += 1;
                }
            }
            assert!(seen > 10, "{name}: read its colours");
        }
    }

    /// The file names are a public contract (README "Paths"): configs outside
    /// Home Manager name them. Changing one breaks those configs.
    #[test]
    fn file_names_are_the_public_contract() {
        let files: Vec<(&str, String)> = BUILTIN
            .iter()
            .map(|n| (*n, builtin(n).unwrap().file))
            .collect();
        let want = [
            ("kitty", "kitty.conf"),
            ("btop", "btop.theme"),
            ("tmux", "tmux.conf"),
            ("hyprland", "hyprland.lua"),
            ("vesktop", "vesktop/spectra.theme.css"),
            ("fish", "fish.fish"),
            ("nvim", "nvim.lua"),
            ("starship", "starship.toml"),
            ("obsidian", "obsidian/spectra.css"),
            ("gtk", "gtk.css"),
            ("zen", "zen.css"),
            ("signal", "signal.css"),
            ("element", "element.css"),
            ("teams", "teams.css"),
            ("prism", "prism/theme.json"),
            ("vimium", "vimium.css"),
            ("qutebrowser", "qutebrowser.py"),
        ];
        assert_eq!(
            files,
            want.map(|(n, f)| (n, f.to_string())).to_vec(),
            "also update README, the Nix `files` option and 116"
        );
    }

    #[test]
    fn file_names_stay_inside() {
        for ok in ["a.conf", "vesktop/x.css"] {
            assert!(valid_file(ok), "{ok}");
        }
        for bad in ["", "/etc/x", "../x", "a/../b", "a/b/c", ".hidden", "a//b"] {
            assert!(!valid_file(bad), "{bad}");
        }
    }
}
