//! Where theming reads and writes (see `spectra_servicekit::paths`).

use std::path::PathBuf;

use spectra_servicekit::App;
pub use spectra_servicekit::env::{Env, env, set};

pub const APP: App = App {
    name: "theming",
    bin: "spectra-theming",
    bin_env: "SPECTRA_THEMING",
    config_env: "SPECTRA_THEMING_CONFIG",
    unit: "spectra-theming.service",
};

/// `$XDG_STATE_HOME/spectra/theming`: the only directory theming writes to.
pub fn out_dir(env: Env) -> Option<PathBuf> {
    APP.state_dir(env)
}

/// Spectra's theme.json: `$XDG_STATE_HOME/spectra/theme.json`.
pub fn theme_json(env: Env) -> Option<PathBuf> {
    Some(out_dir(env)?.parent()?.join("theme.json"))
}

/// `$XDG_CONFIG_HOME`, else `~/.config`.
pub fn config_home(env: Env) -> Option<PathBuf> {
    set(env, "XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| set(env, "HOME").map(|h| PathBuf::from(h).join(".config")))
}

/// A path from your config: absolute as given, else from your home.
pub fn in_home(env: Env, p: &std::path::Path) -> Option<PathBuf> {
    if p.is_absolute() {
        return Some(p.to_path_buf());
    }
    Some(PathBuf::from(set(env, "HOME")?).join(p))
}

/// Vesktop's themes folder (Vencord's `THEMES_DIR` there).
pub fn vesktop_themes(env: Env) -> Option<PathBuf> {
    Some(config_home(env)?.join("vesktop/themes"))
}

/// Kvantum's config folder (`$XDG_CONFIG_HOME/Kvantum`), where it looks for themes.
pub fn kvantum_dir(env: Env) -> Option<PathBuf> {
    Some(config_home(env)?.join("Kvantum"))
}

/// Prism Launcher's themes folder (`$XDG_DATA_HOME/PrismLauncher/themes`).
pub fn prism_themes(env: Env) -> Option<PathBuf> {
    let data = set(env, "XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| set(env, "HOME").map(|h| PathBuf::from(h).join(".local/share")))?;
    Some(data.join("PrismLauncher/themes"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsString;

    #[test]
    fn prism_themes_follow_xdg_data_home() {
        let e = |k: &str| -> Option<OsString> { (k == "HOME").then(|| "/h".into()) };
        assert_eq!(
            prism_themes(&e),
            Some("/h/.local/share/PrismLauncher/themes".into())
        );
        let x = |k: &str| -> Option<OsString> { (k == "XDG_DATA_HOME").then(|| "/d".into()) };
        assert_eq!(prism_themes(&x), Some("/d/PrismLauncher/themes".into()));
    }

    #[test]
    fn config_paths() {
        let e = |k: &str| -> Option<OsString> { (k == "HOME").then(|| "/h".into()) };
        assert_eq!(vesktop_themes(&e), Some("/h/.config/vesktop/themes".into()));
        assert_eq!(
            in_home(&e, "Obsidian/main".as_ref()),
            Some("/h/Obsidian/main".into())
        );
        assert_eq!(in_home(&e, "/v".as_ref()), Some("/v".into()));
        let x = |k: &str| -> Option<OsString> {
            match k {
                "HOME" => Some("/h".into()),
                "XDG_CONFIG_HOME" => Some("/c".into()),
                _ => None,
            }
        };
        assert_eq!(vesktop_themes(&x), Some("/c/vesktop/themes".into()));
        assert_eq!(kvantum_dir(&x), Some("/c/Kvantum".into()));
    }

    #[test]
    fn under_spectra_state() {
        let e = |k: &str| -> Option<OsString> { (k == "HOME").then(|| "/h".into()) };
        assert_eq!(out_dir(&e), Some("/h/.local/state/spectra/theming".into()));
        assert_eq!(
            theme_json(&e),
            Some("/h/.local/state/spectra/theme.json".into())
        );
    }
}
