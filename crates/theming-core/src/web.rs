//! The `zen-web` target: Catppuccin userstyles (catppuccin/userstyles, MIT)
//! for the sites you pick, compiled with Spectra's colours into one CSS file
//! the Zen loader registers as a user sheet (it reaches every page; each
//! style's own `@-moz-document` keeps it to its site). What Stylus did with
//! a fixed flavour, live. This part is pure: the LESS source for one style
//! and the rewrite of what lessc makes of it (the service runs lessc).

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::Deserialize;
use spectra_theme_file::ThemeFile;

pub mod docs;
pub mod important;
pub mod mail;
pub mod nixsearch;
pub mod palette;
pub mod usercss;

pub const TARGET: &str = "zen-web";
pub const FILE: &str = "zen-web.css";
/// Where the styles import Catppuccin's lib from; read from `userstyles` instead.
const LIB_URL: &str = "https://userstyles.catppuccin.com/lib/";
const FLAVOURS: [&str; 4] = ["latte", "frappe", "macchiato", "mocha"];

#[derive(Deserialize, Debug, Clone, PartialEq, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Web {
    /// Catppuccin userstyles to render for the `zen-web` target, by their
    /// folder in catppuccin/userstyles (`styles/<name>`), e.g. `proton`,
    /// `github`, `youtube`. Each applies only to its own site. Built in:
    /// `spectra-docs`, Spectra's docs site in your theme's colours.
    pub styles: Vec<String>,
    /// The accent the styles use (a Catppuccin colour name: `blue` is
    /// Spectra's base0D, `mauve` base0E, …).
    pub accent: String,
    /// A style's own options (its `@var`s, as in Stylus), by style, e.g.
    /// `{ github = { zen = "1" } }`. Values are LESS. Default: the style's.
    pub options: BTreeMap<String, BTreeMap<String, String>>,
    /// Mail bodies in Proton Mail (the `proton` style leaves them light, as
    /// sent): `filter` maps every mail's colours onto Spectra's (white →
    /// background, black → text, hues kept, images toned back; like Dark
    /// Reader's filter mode), `theme` (default) colours only mails that set none
    /// and keeps the mail as designed (its own dark CSS never fires),
    /// `original` leaves them as sent.
    pub mail: mail::Mail,
    /// A catppuccin/userstyles checkout (with `lib/` and `styles/`). The
    /// home-manager module sets a pinned copy.
    pub userstyles: Option<PathBuf>,
    /// The LESS compiler. Default: `lessc` on PATH; the home-manager module
    /// sets nixpkgs' lessc.
    pub lessc: Option<PathBuf>,
}

impl Default for Web {
    fn default() -> Self {
        Web {
            styles: Vec::new(),
            accent: "blue".into(),
            options: BTreeMap::new(),
            mail: mail::Mail::default(),
            userstyles: None,
            lessc: None,
        }
    }
}

/// What the service needs to render the target.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spec {
    pub styles: Vec<String>,
    pub accent: String,
    pub options: BTreeMap<String, BTreeMap<String, String>>,
    pub mail: mail::Mail,
    pub userstyles: PathBuf,
    pub lessc: PathBuf,
}

impl Web {
    pub fn validate(&self) -> Result<(), String> {
        let name_ok = |s: &str| {
            !s.is_empty()
                && !s.starts_with('.')
                && s.chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        };
        if let Some(s) = self.styles.iter().find(|s| !name_ok(s)) {
            return Err(format!("web.styles: {s:?} is not a style folder name"));
        }
        if !palette::NAMES.contains(&self.accent.as_str()) {
            return Err(format!(
                "web.accent: {:?} is not a Catppuccin colour name",
                self.accent
            ));
        }
        for (style, vars) in &self.options {
            if let Some(k) = vars.keys().find(|k| !name_ok(k) || k.contains('.')) {
                return Err(format!("web.options.{style}: {k:?} is not a variable name"));
            }
        }
        Ok(())
    }

    pub fn spec(&self) -> Option<Spec> {
        Some(Spec {
            styles: self.styles.clone(),
            accent: self.accent.clone(),
            options: self.options.clone(),
            mail: self.mail,
            userstyles: self.userstyles.clone()?,
            lessc: self.lessc.clone().unwrap_or_else(|| "lessc".into()),
        })
    }
}

/// The style's file in the checkout.
pub fn style_path(spec: &Spec, style: &str) -> PathBuf {
    spec.userstyles
        .join("styles")
        .join(style)
        .join("catppuccin.user.less")
}

/// The LESS to compile for one style: its options, the style with its lib
/// read from the checkout, then Spectra's colours as every flavour (a
/// light Spectra theme picks `latte`, so the styles' light rules apply).
pub fn source(spec: &Spec, style: &str, text: &str, theme: &ThemeFile) -> Option<String> {
    let colours = palette::from_base16(&theme.base16)?;
    let flavour = if theme.mode == "light" {
        "latte"
    } else {
        "macchiato"
    };
    let mut out = String::new();
    let own = spec.options.get(style);
    for (name, value) in usercss::defaults(text) {
        let v = match name.as_str() {
            "lightFlavor" | "darkFlavor" => flavour.to_string(),
            "accentColor" => spec.accent.clone(),
            _ => own.and_then(|o| o.get(&name)).cloned().unwrap_or(value),
        };
        out.push_str(&format!("@{name}: {v};\n"));
    }
    let lib = format!("{}/lib/", spec.userstyles.display());
    out.push_str(&text.replace(LIB_URL, &lib));
    out.push('\n');
    let map = |f: &dyn Fn(&str) -> String| {
        let one: String = palette::NAMES
            .iter()
            .map(|n| format!(" @{n}: {};", f(&colours[n])))
            .collect();
        let all: String = FLAVOURS
            .iter()
            .map(|fl| format!(" @{fl}: {{{one} }};"))
            .collect();
        format!("{{{all} }}")
    };
    out.push_str(&format!("@catppuccin: {};\n", map(&|c| c.to_string())));
    out.push_str(&format!(
        "@catppuccin-filters: {};\n",
        map(&|c| palette::filter(c))
    ));
    Some(out)
}

/// Spectra's own CSS after a compiled style (plain CSS, not through LESS):
/// the mail bodies for the mail styles (`mail`), the leftovers of `nixos-search`.
pub fn extra(spec: &Spec, style: &str, text: &str, theme: &ThemeFile) -> Option<String> {
    let mail = mail::STYLES.contains(&style);
    if !mail && style != nixsearch::STYLE {
        return None;
    }
    let colours = palette::from_base16(&theme.base16)?;
    let sites = mail::sites(text)?;
    if mail {
        mail::rules(
            spec.mail,
            sites,
            &colours,
            &spec.accent,
            theme.mode != "light",
        )
    } else {
        nixsearch::rules(sites, &colours, &spec.accent)
    }
}

/// The file the loader reads: every compiled style, rewritten to win as a
/// user sheet. The first line carries Spectra's mode for the loader.
pub fn sheet(compiled: &[(String, String)], mode: &str) -> String {
    let mut out = format!("/* spectra-mode: {mode} */\n");
    out.push_str(
        "/* Spectra's colours for web pages, written by spectra-theming: Catppuccin\n \
         * userstyles (MIT, Catppuccin, https://github.com/catppuccin/userstyles) compiled\n \
         * with Spectra's palette and loaded live by the Zen loader as a user sheet.\n \
         * Every declaration is !important: a user sheet loses to the page's own CSS\n \
         * otherwise. Delete-safe: without this file the loader drops the sheet. */\n",
    );
    for (style, css) in compiled {
        out.push_str(&format!("\n/* {style} */\n{}\n", important::rewrite(css)));
    }
    out
}

#[cfg(test)]
mod tests;
