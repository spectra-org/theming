//! The `icons` target: Spectra's app icons in the theme's colours, as a tiny
//! icon theme in theming's directory (`share/icons/hicolor/scalable/apps`).
//! Home Manager puts `<theming>/share` first in `XDG_DATA_DIRS`, so a
//! launcher finds these before the packaged icons; without the files it
//! finds the packaged ones. No `index.theme` here: one would hide the
//! system's hicolor directories. Each app owns its icon: its package installs
//! one template (`share/icons/spectra-templates/<icon>.svg`, the kit's
//! `installIcon`, which also makes the packaged icon from it), found here in
//! the XDG data dirs; the templates name colour slots (`{{icon-ink}}`), which
//! a [`Style`] maps to theme colours. An app not installed is not themed.

use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::paths::{Env, set};
use crate::targets::{Kind, Reload, Restore, Target};

pub const TARGET: &str = "icons";

/// Where the icons go, relative to theming's directory.
pub const DIR: &str = "share/icons/hicolor/scalable/apps";

/// Where an app's package installs its icon template, in a data dir: under
/// `icons` because every profile links that (a NixOS user profile links only
/// `environment.pathsToLink`); no `index.theme`, so icon lookup skips it.
pub const TEMPLATES: &str = "icons/spectra-templates";

/// The browser extension's toolbar icon (read by its native host): built in,
/// the extension has no package of its own; an installed template replaces it.
const BROWSER: (&str, &str) = (
    "spectra-browser",
    include_str!("templates/icons/spectra-browser.svg"),
);

/// A template larger than this is not an icon.
pub const MAX_TEMPLATE: usize = 64 * 1024;

/// An icon (its name, the desktop entries' `Icon=`) and its template.
#[derive(Clone, Debug, PartialEq)]
pub struct Template {
    pub icon: String,
    pub src: String,
}

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, serde::Serialize, schemars::JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum Style {
    /// The packaged look in the theme's colours: a surface tile,
    /// primary strokes, a tertiary accent (with Catppuccin: the packaged
    /// icons exactly).
    #[default]
    Primary,
    /// One hue: a primary-container tile, light strokes on it, the
    /// primary as the accent.
    Tonal,
}

#[derive(Deserialize, Debug, Clone, PartialEq, Default, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Icons {
    /// Which theme colours the icons take: `primary` (default) or `tonal`.
    pub style: Style,
    /// The icon theme for each mode (e.g. `Papirus-Light`/`Papirus-Dark`),
    /// switched live in dconf's `icon-theme` by the `dconf` target (needs
    /// it). Home Manager: Stylix's `icons.light`/`icons.dark` by default.
    pub variants: Option<Variants>,
}

#[derive(Deserialize, Debug, Clone, PartialEq, Default, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Variants {
    /// The icon theme while Spectra is light.
    #[schemars(length(min = 1, max = 128))]
    pub light: String,
    /// The icon theme while Spectra is dark.
    #[schemars(length(min = 1, max = 128))]
    pub dark: String,
}

impl Variants {
    pub fn validate(&self) -> Result<(), String> {
        for (k, v) in [("light", &self.light), ("dark", &self.dark)] {
            if v.is_empty() || v.len() > 128 || v.chars().any(char::is_control) {
                return Err(format!("icons.variants.{k}: an icon theme name"));
            }
        }
        Ok(())
    }
}

/// Slot → theme colour (a base16 key or a role, see `render`).
fn slots(style: Style) -> [(&'static str, &'static str); 6] {
    match style {
        Style::Primary => [
            ("tile", "base00"),
            ("rim", "base02"),
            ("muted", "base02"),
            ("ink", "base0D"),
            ("accent", "base0E"),
            ("warm", "base0A"),
        ],
        Style::Tonal => [
            ("tile", "primaryContainer"),
            ("rim", "primary"),
            ("muted", "onPrimary"),
            ("ink", "onPrimaryContainer"),
            ("accent", "primary"),
            ("warm", "primary"),
        ],
    }
}

/// An icon template with its slots named as theme colours, ready for
/// `render::render`.
pub fn template(src: &str, style: Style) -> String {
    slots(style)
        .iter()
        .fold(src.to_string(), |t, (slot, colour)| {
            t.replace(
                &format!("{{{{icon-{slot}}}}}"),
                &format!("{{{{{colour}}}}}"),
            )
        })
}

pub fn file(icon: &str) -> String {
    format!("{DIR}/{icon}.svg")
}

/// The target name of one icon in the manifest (`icons:spectra-music`).
pub fn target_name(icon: &str) -> String {
    format!("{TARGET}:{icon}")
}

/// An icon file in [`DIR`]: a plain `.svg` name, nothing deeper.
pub fn is_file(f: &str) -> bool {
    f.strip_prefix(DIR)
        .and_then(|r| r.strip_prefix('/'))
        .is_some_and(|n| {
            n.ends_with(".svg") && !n.starts_with('.') && !n.contains('/') && n != ".svg"
        })
}

/// The XDG data dirs, most important first: `$XDG_DATA_HOME` (else
/// `~/.local/share`), then `$XDG_DATA_DIRS` (else `/usr/local/share:/usr/share`);
/// relative entries are ignored, as the spec says.
pub fn data_dirs(env: Env) -> Vec<PathBuf> {
    let home = set(env, "XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| set(env, "HOME").map(|h| PathBuf::from(h).join(".local/share")));
    let dirs = set(env, "XDG_DATA_DIRS").unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    home.into_iter()
        .chain(std::env::split_paths(&dirs))
        .filter(|d| d.is_absolute())
        .collect()
}

/// The installed apps' templates in `dirs` (the first dir with an icon wins)
/// and the browser's, sorted by icon. A file that is not a plain slotted
/// SVG is skipped.
pub fn discover(dirs: &[PathBuf]) -> Vec<Template> {
    let mut found = std::collections::BTreeMap::new();
    for dir in dirs {
        let Ok(entries) = std::fs::read_dir(dir.join(TEMPLATES)) else {
            continue;
        };
        for e in entries.flatten() {
            let name = e.file_name();
            let Some(icon) = name.to_str().and_then(icon_name) else {
                continue;
            };
            if found.contains_key(icon) {
                continue;
            }
            if let Some(src) = read_template(&e.path()) {
                found.insert(icon.to_string(), src);
            }
        }
    }
    found
        .entry(BROWSER.0.to_string())
        .or_insert_with(|| BROWSER.1.to_string());
    found
        .into_iter()
        .map(|(icon, src)| Template { icon, src })
        .collect()
}

/// `<icon>.svg` → `<icon>`: letters, digits, `.`, `-`, `_`, no leading dot.
fn icon_name(file: &str) -> Option<&str> {
    let icon = file.strip_suffix(".svg")?;
    (!icon.is_empty()
        && !icon.starts_with('.')
        && icon
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_')))
    .then_some(icon)
}

/// A small SVG file whose only placeholders are icon slots.
fn read_template(path: &Path) -> Option<String> {
    let meta = std::fs::metadata(path).ok()?;
    if !meta.is_file() || meta.len() > MAX_TEMPLATE as u64 {
        return None;
    }
    let src = std::fs::read_to_string(path).ok()?;
    let slots = slots(Style::Primary).map(|(s, _)| s);
    let mut rest = src.as_str();
    while let Some(i) = rest.find("{{") {
        let (slot, tail) = rest[i + 2..].split_once("}}")?;
        if !slot
            .strip_prefix("icon-")
            .is_some_and(|s| slots.contains(&s))
        {
            return None;
        }
        rest = tail;
    }
    src.contains("<svg").then_some(src)
}

/// One include target per icon: a missing file means the packaged icon, so
/// `off` just removes them. Nothing to reload: launchers look icons up
/// again (Spectra's own QML follows the manifest), other apps at restart.
pub fn targets(style: Style, templates: &[Template]) -> Vec<Target> {
    templates
        .iter()
        .map(|t| Target {
            name: target_name(&t.icon),
            file: file(&t.icon),
            kind: Kind::Include,
            restore: Restore::Reread,
            template: template(&t.src, style),
            reload: Reload::None,
            revert_reload: None,
            fallback: None,
            web: None,
        })
        .collect()
}

#[cfg(test)]
mod tests;
