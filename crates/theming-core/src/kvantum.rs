//! The `kvantum` target (133, experimental): a Kvantum theme `Spectra` from
//! the live base16 colours, so Qt apps started after a theme change get its
//! colours and light/dark. The templates are Stylix's `Base16Kvantum` (MIT,
//! Daniel Thwaites and the Stylix contributors), the highlight on base0D
//! (Spectra's primary) instead of base0E.
//!
//! Kvantum finds themes only in its config folder (and `~/.themes`, its
//! package), never in theming's, and has no file watcher: the service copies
//! both files to `<Kvantum>/Spectra/`, which running Qt apps never re-read.
//! A pointer: your Nix names `Spectra` in kvantum.kvconfig, so `off` leaves
//! your fallback in the copies; a revert removes them and the folder.

use crate::targets::{Kind, Reload, Restore, Target};

pub const TARGET: &str = "kvantum";
/// The theme's name, its folder in Kvantum's config folder and its files'.
pub const THEME: &str = "Spectra";

/// Relative to theming's directory; a stable contract (README "Paths").
pub const FILES: [(&str, &str); 2] = [
    (
        "kvantum/Spectra.kvconfig",
        include_str!("templates/kvantum/Spectra.kvconfig"),
    ),
    (
        "kvantum/Spectra.svg",
        include_str!("templates/kvantum/Spectra.svg"),
    ),
];

/// The target name of one file in the manifest (`kvantum:kvantum/Spectra.svg`).
pub fn target_name(file: &str) -> String {
    format!("{TARGET}:{file}")
}

pub fn is_part(name: &str) -> bool {
    name.strip_prefix(TARGET)
        .is_some_and(|r| r.starts_with(':'))
}

pub fn targets() -> Vec<Target> {
    FILES
        .iter()
        .map(|(file, template)| Target {
            name: target_name(file),
            file: file.to_string(),
            kind: Kind::Pointer,
            restore: Restore::Reread,
            template: template.to_string(),
            reload: Reload::None,
            revert_reload: None,
            fallback: None,
            web: None,
        })
        .collect()
}

#[derive(serde::Deserialize, Debug, Clone, PartialEq, Default, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Kvantum {
    /// Kvantum's config folder; the theme is copied to `<dir>/Spectra/`
    /// (only while the folder exists). Default: `$XDG_CONFIG_HOME/Kvantum`.
    pub dir: Option<std::path::PathBuf>,
}

#[cfg(test)]
#[path = "kvantum_tests.rs"]
mod tests;
