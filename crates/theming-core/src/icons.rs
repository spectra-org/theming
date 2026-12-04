//! The `icons` target: Spectra's app icons in the theme's colours, as a tiny
//! icon theme in theming's directory (`share/icons/hicolor/scalable/apps`).
//! Home Manager puts `<theming>/share` first in `XDG_DATA_DIRS`, so a
//! launcher finds these before the packaged icons; without the files it
//! finds the packaged ones. No `index.theme` here: one would hide the
//! system's hicolor directories. The shapes are the packaged icons'; the
//! templates name colour slots (`{{icon-ink}}`), which a [`Style`] maps to
//! theme colours.

use serde::Deserialize;

use crate::targets::{Kind, Reload, Restore, Target};

pub const TARGET: &str = "icons";

/// Where the icons go, relative to theming's directory.
pub const DIR: &str = "share/icons/hicolor/scalable/apps";

/// Icon name → template. The names are the packaged icons' (the desktop
/// entries' `Icon=`); `spectra-browser` is the extension's toolbar icon,
/// read by its native host.
pub const ICONS: [(&str, &str); 6] = [
    (
        "spectra-music",
        include_str!("templates/icons/spectra-music.svg"),
    ),
    (
        "spectra-home",
        include_str!("templates/icons/spectra-home.svg"),
    ),
    (
        "spectra-vault",
        include_str!("templates/icons/spectra-vault.svg"),
    ),
    (
        "spectra-calendar",
        include_str!("templates/icons/spectra-calendar.svg"),
    ),
    (
        "spectra-files",
        include_str!("templates/icons/spectra-files.svg"),
    ),
    (
        "spectra-browser",
        include_str!("templates/icons/spectra-browser.svg"),
    ),
];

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

/// One include target per icon: a missing file means the packaged icon, so
/// `off` just removes them. Nothing to reload: launchers look icons up
/// again (Spectra's own QML follows the manifest), other apps at restart.
pub fn targets(style: Style) -> Vec<Target> {
    ICONS
        .iter()
        .map(|(icon, src)| Target {
            name: target_name(icon),
            file: file(icon),
            kind: Kind::Include,
            restore: Restore::Reread,
            template: template(src, style),
            reload: Reload::None,
            revert_reload: None,
            fallback: None,
            web: None,
        })
        .collect()
}

#[cfg(test)]
mod tests;
