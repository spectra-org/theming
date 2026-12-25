//! How likely each target is to break when its app updates, and the
//! loaders and patches some targets need. A file format an app documents
//! rarely breaks; CSS against an app's internal class names or variables
//! breaks on its redesigns; code that runs inside an app (a privileged
//! loader, an archive or source patch, a config hook) breaks on its
//! internals and is experimental. Mirrored in unit.toml (a test
//! keeps the two the same) and shown by `spectra-theming status`.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Risk {
    Low,
    Medium,
    High,
}

impl Risk {
    pub fn name(self) -> &'static str {
        match self {
            Risk::Low => "low",
            Risk::Medium => "medium",
            Risk::High => "high",
        }
    }

    /// High risk is experimental; the rest stable.
    pub fn tier(self) -> &'static str {
        match self {
            Risk::High => "experimental",
            _ => "stable",
        }
    }
}

/// A target or a mechanism a target needs.
pub struct Part {
    pub name: &'static str,
    pub risk: Risk,
    /// The loader or patch the target needs (another part), if any.
    pub needs: Option<&'static str>,
    pub why: &'static str,
}

const fn p(name: &'static str, risk: Risk, needs: Option<&'static str>, why: &'static str) -> Part {
    Part {
        name,
        risk,
        needs,
        why,
    }
}

use Risk::{High, Low, Medium};

pub const PARTS: &[Part] = &[
    p("kitty", Low, None, "kitty's documented colour include"),
    p("tmux", Low, None, "tmux options, ANSI palette by default"),
    p("btop", Low, None, "btop's theme file"),
    p("fish", Low, None, "fish colour variables, ANSI by default"),
    p("starship", Low, None, "starship palette, ANSI by default"),
    p(
        "gtk",
        Low,
        None,
        "an @import in gtk.css; live reload needs gtk-portal",
    ),
    p("obsidian", Low, None, "an Obsidian CSS snippet"),
    p(
        "prism",
        Low,
        Some("prism-patch"),
        "Prism's theme file; live reload needs the patch",
    ),
    p("hyprland", Low, None, "Hyprland colour variables"),
    p(
        "vesktop",
        Medium,
        None,
        "Discord's CSS variables and class names",
    ),
    p(
        "signal",
        Medium,
        Some("electron-loader"),
        "Signal's CSS variables",
    ),
    p(
        "element",
        Medium,
        Some("electron-loader"),
        "Element's CSS variables",
    ),
    p(
        "teams",
        Low,
        Some("electron-loader"),
        "only the light/dark marker",
    ),
    p("zen", Medium, Some("zen-loader"), "Zen's chrome CSS"),
    p(
        "zen-web",
        Medium,
        Some("zen-loader"),
        "Catppuccin userstyles' selectors",
    ),
    p("vimium", Medium, Some("zen-loader"), "Vimium's selectors"),
    p("nvim", Medium, None, "Catppuccin for Neovim's internals"),
    p("qutebrowser", High, None, "a hook sourced into config.py"),
    p(
        "zen-loader",
        High,
        None,
        "a privileged autoconfig script inside Zen",
    ),
    p(
        "electron-loader",
        High,
        None,
        "a loader patched into Signal's and Element's app.asar",
    ),
    p(
        "prism-patch",
        High,
        None,
        "a source patch of Prism Launcher",
    ),
    p(
        "gtk-portal",
        High,
        None,
        "Spectra as the Settings portal, nudging GTK to re-read",
    ),
    p(
        "dconf",
        High,
        None,
        "writes two of your dconf keys (put back by off and revert)",
    ),
    p(
        "cursor",
        High,
        None,
        "a cursor theme from a source theme's SVGs; hyprctl setcursor and dconf's cursor-theme",
    ),
    p(
        "kvantum",
        High,
        None,
        "a theme folder in Kvantum's config; Qt apps read it at their start only",
    ),
];

pub fn of(name: &str) -> Option<&'static Part> {
    PARTS.iter().find(|p| p.name == name)
}

/// `medium (needs zen-loader: high, experimental)`, for `status`.
pub fn describe(name: &str) -> String {
    // One file of a target with several (`kvantum:kvantum/Spectra.svg`).
    let name = name.split(':').next().unwrap_or(name);
    let Some(p) = of(name) else {
        return "risk unknown (own target)".into();
    };
    let mut s = format!("{} risk, {}", p.risk.name(), p.risk.tier());
    if let Some(n) = p.needs.and_then(of) {
        s += &format!(" (needs {}: {}, {})", n.name, n.risk.name(), n.risk.tier());
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::targets::BUILTIN;

    #[test]
    fn every_builtin_target_has_a_risk() {
        for t in BUILTIN.iter().chain(&["zen-web"]) {
            assert!(of(t).is_some(), "{t} has no risk");
        }
        for p in PARTS {
            if let Some(n) = p.needs {
                assert!(of(n).is_some(), "{}: needs unknown {n}", p.name);
            }
        }
    }

    /// unit.toml lists the same parts.
    #[test]
    fn the_unit_toml_lists_the_same_parts() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../unit.toml");
        let Ok(text) = std::fs::read_to_string(path) else {
            return; // the Nix test build has no unit.toml
        };
        let t: toml::Table = toml::from_str(&text).unwrap();
        let rows = t["parts"].as_array().unwrap();
        let got: Vec<(String, String, String)> = rows
            .iter()
            .map(|r| {
                let s = |k: &str| r[k].as_str().unwrap().to_string();
                (s("name"), s("risk"), s("tier"))
            })
            .collect();
        let want: Vec<(String, String, String)> = PARTS
            .iter()
            .map(|p| (p.name.into(), p.risk.name().into(), p.risk.tier().into()))
            .collect();
        assert_eq!(got, want, "unit.toml [[parts]] differs from risk::PARTS");
    }
}
