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
mod tests;
