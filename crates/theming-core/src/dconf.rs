//! The `dconf` target (132): Spectra's light/dark, and with `icons.variants`
//! the icon theme, in the dconf keys GTK, xdg-desktop-portal-gtk, Electron
//! and Qt read. The one recorded exception to "no dconf" (116 rule 1): these
//! two keys only; the value before theming is kept in the manifest
//! (`manifest::Setting`) and put back by `off` and `revert` while the key
//! still holds what theming wrote. No file: nothing is rendered.

use serde::Deserialize;

use crate::icons::Variants;

pub const TARGET: &str = "dconf";
pub const COLOR_SCHEME: &str = "/org/gnome/desktop/interface/color-scheme";
pub const ICON_THEME: &str = "/org/gnome/desktop/interface/icon-theme";
/// Every key the target may write; nothing else is ever touched.
pub const KEYS: [&str; 2] = [COLOR_SCHEME, ICON_THEME];

#[derive(Deserialize, Debug, Clone, PartialEq, Default, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Dconf {
    /// The dconf command (`dconf read|write|reset`). Default: `dconf` from
    /// PATH; Home Manager sets the packaged one.
    pub command: Option<String>,
}

impl Dconf {
    pub fn command(&self) -> Vec<String> {
        vec![self.command.clone().unwrap_or_else(|| "dconf".into())]
    }
}

/// A GVariant string literal, as `dconf write` takes it.
pub fn quote(s: &str) -> String {
    let mut out = String::from("'");
    for c in s.chars() {
        if c == '\'' || c == '\\' {
            out.push('\\');
        }
        out.push(c);
    }
    out.push('\'');
    out
}

/// The keys and values (GVariant text) for a theme's `mode`.
pub fn want(mode: &str, icons: Option<&Variants>) -> Vec<(String, String)> {
    let light = mode == "light";
    let scheme = if light { "prefer-light" } else { "prefer-dark" };
    let mut v = vec![(COLOR_SCHEME.to_string(), quote(scheme))];
    if let Some(i) = icons {
        let name = if light { &i.light } else { &i.dark };
        v.push((ICON_THEME.to_string(), quote(name)));
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_like_gvariant() {
        assert_eq!(quote("prefer-dark"), "'prefer-dark'");
        assert_eq!(quote("it's\\"), r"'it\'s\\'");
    }

    #[test]
    fn mode_picks_scheme_and_icons() {
        let v = Variants {
            light: "Papirus-Light".into(),
            dark: "Papirus-Dark".into(),
        };
        assert_eq!(
            want("light", Some(&v)),
            [
                (COLOR_SCHEME.into(), "'prefer-light'".into()),
                (ICON_THEME.into(), "'Papirus-Light'".into())
            ]
        );
        // Anything but light is dark (a theme always says one of the two).
        assert_eq!(
            want("dark", None),
            [(COLOR_SCHEME.to_string(), "'prefer-dark'".to_string())]
        );
        assert!(
            want("dark", Some(&v))
                .iter()
                .all(|(k, _)| KEYS.contains(&k.as_str()))
        );
    }
}
