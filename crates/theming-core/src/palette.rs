//! The `palette` target: the live base16 colours as plain files for any
//! other tool, `palette.yaml` (a base16 scheme, tinted-theming format: what
//! Stylix and base16 builders read) and `palette.json` (the same, versioned).
//! Include kind: a missing file means the tool's own colours, so `off`
//! removes both. Nothing to reload: tools read them when they want.

use crate::targets::{Kind, Reload, Restore, Target};

pub const TARGET: &str = "palette";

/// Relative to theming's directory; a stable contract (README "Paths").
pub const FILES: [(&str, &str); 2] = [
    ("palette.yaml", include_str!("templates/palette.yaml")),
    ("palette.json", include_str!("templates/palette.json")),
];

/// The target name of one file in the manifest (`palette:palette.yaml`).
pub fn target_name(file: &str) -> String {
    format!("{TARGET}:{file}")
}

pub fn targets() -> Vec<Target> {
    FILES
        .iter()
        .map(|(file, template)| Target {
            name: target_name(file),
            file: file.to_string(),
            kind: Kind::Include,
            restore: Restore::Reread,
            template: template.to_string(),
            reload: Reload::None,
            revert_reload: None,
            fallback: None,
            web: None,
        })
        .collect()
}

#[cfg(test)]
#[path = "palette_tests.rs"]
mod tests;
