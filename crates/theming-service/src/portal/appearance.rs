//! What the portal says, and when (pure but `view`, which only reads). It describes the gtk.css
//! theming serves: its `mode` line and its accent, so GTK's colours and the
//! portal's light/dark never disagree.

use std::path::Path;

use spectra_theming_core::manifest::{self, Manifest};

/// The gtk target's file in theming's directory.
pub const FILE: &str = "gtk.css";
pub const NAMESPACE: &str = "org.freedesktop.appearance";
pub const COLOR_SCHEME: &str = "color-scheme";
pub const ACCENT: &str = "accent-color";
pub const REDUCED_MOTION: &str = "reduced-motion";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Appearance {
    pub dark: bool,
    /// sRGB, 0..1.
    pub accent: [f64; 3],
}

impl Appearance {
    /// The portal's `color-scheme`: 1 prefer dark, 2 prefer light.
    pub fn color_scheme(&self) -> u32 {
        if self.dark { 1 } else { 2 }
    }
}

/// From a rendered gtk.css: `/* mode: dark */` and `accent_bg_color`.
pub fn from_css(css: &str) -> Option<Appearance> {
    let mode = css
        .lines()
        .find_map(|l| l.trim().strip_prefix("/* mode: "))?
        .trim_end_matches("*/")
        .trim();
    let hex = css
        .lines()
        .find_map(|l| l.trim().strip_prefix("@define-color accent_bg_color #"))?
        .trim_end_matches(';')
        .trim();
    if hex.len() != 6 {
        return None;
    }
    let c = |i: usize| {
        u8::from_str_radix(hex.get(i..i + 2)?, 16)
            .ok()
            .map(|v| f64::from(v) / 255.0)
    };
    Some(Appearance {
        dark: mode != "light",
        accent: [c(0)?, c(2)?, c(4)?],
    })
}

/// What the portal sees in theming's directory.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct View {
    /// gtk.css's hash; `None` when there is none.
    pub css: Option<String>,
    /// Set while the gtk target is live: theming follows the theme (not
    /// `off`) and gtk.css is what theming last rendered (not a fallback).
    pub live: Option<Appearance>,
}

/// Reads theming's directory (read only).
pub fn view(root: &Path) -> View {
    let css = std::fs::read_to_string(root.join(FILE)).ok();
    let rendered = std::fs::read_to_string(root.join(manifest::FILE))
        .ok()
        .and_then(|t| Manifest::parse(&t))
        .and_then(|m| m.entry("gtk").map(|e| e.hash.clone()));
    let off = root.join(crate::out::OFF).exists();
    let hash = css.as_deref().map(manifest::hash);
    let live = match (&css, off) {
        (Some(text), false) if hash.is_some() && hash == rendered => from_css(text),
        _ => None,
    };
    View { css: hash, live }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Key {
    ColorScheme,
    Accent,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    /// Announce a value; `None`: the next backend's (Spectra stopped saying it).
    Set(Key, Option<Value>),
    /// GTK re-reads gtk.css: `reduced-motion` flipped and set back.
    Pulse,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Value {
    ColorScheme(u32),
    Accent([f64; 3]),
}

/// The signals for a change from `prev` to `next`, in order.
pub fn plan(prev: &View, next: &View) -> Vec<Step> {
    let mut steps = Vec::new();
    let scheme = |v: &View| v.live.map(|a| Value::ColorScheme(a.color_scheme()));
    let accent = |v: &View| v.live.map(|a| Value::Accent(a.accent));
    if scheme(prev) != scheme(next) {
        steps.push(Step::Set(Key::ColorScheme, scheme(next)));
    }
    if accent(prev) != accent(next) {
        steps.push(Step::Set(Key::Accent, accent(next)));
    }
    if prev.css != next.css {
        steps.push(Step::Pulse);
    }
    steps
}

/// `ReadAll`'s filter: an empty list, the name, or a `prefix*` glob.
pub fn wanted(patterns: &[String], namespace: &str) -> bool {
    patterns.is_empty()
        || patterns.iter().any(|p| match p.strip_suffix('*') {
            Some(prefix) => namespace.starts_with(prefix),
            None => p == namespace,
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn live(dark: bool) -> View {
        View {
            css: Some("a".into()),
            live: Some(Appearance {
                dark,
                accent: [1.0, 0.0, 0.0],
            }),
        }
    }

    #[test]
    fn reads_mode_and_accent_from_the_css() {
        let a = from_css("/* x */\n/* mode: light */\n@define-color accent_bg_color #ff8000;\n")
            .unwrap();
        assert!(!a.dark);
        assert_eq!(a.color_scheme(), 2);
        assert_eq!(a.accent, [1.0, 128.0 / 255.0, 0.0]);
        assert!(from_css("@define-color accent_bg_color #ff8000;").is_none());
        assert!(from_css("/* mode: dark */\n@define-color accent_bg_color #ff80;").is_none());
    }

    #[test]
    fn plans() {
        let none = View::default();
        assert!(plan(&none, &none).is_empty());
        assert_eq!(
            plan(&none, &live(true)),
            [
                Step::Set(Key::ColorScheme, Some(Value::ColorScheme(1))),
                Step::Set(Key::Accent, Some(Value::Accent([1.0, 0.0, 0.0]))),
                Step::Pulse
            ]
        );
        // New colours, same mode and accent: only the re-read.
        let mut other = live(true);
        other.css = Some("b".into());
        assert_eq!(plan(&live(true), &other), [Step::Pulse]);
        assert_eq!(
            plan(&live(true), &live(false)),
            [Step::Set(Key::ColorScheme, Some(Value::ColorScheme(2)))]
        );
        // `off`: the fallback is written (new hash), nothing said any more.
        let off = View {
            css: Some("fallback".into()),
            live: None,
        };
        assert_eq!(
            plan(&live(true), &off),
            [
                Step::Set(Key::ColorScheme, None),
                Step::Set(Key::Accent, None),
                Step::Pulse
            ]
        );
    }

    #[test]
    fn namespace_globs() {
        let p = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(wanted(&[], NAMESPACE));
        assert!(wanted(&p(&["org.freedesktop.*"]), NAMESPACE));
        assert!(wanted(&p(&[NAMESPACE]), NAMESPACE));
        assert!(!wanted(&p(&["org.gnome.*"]), NAMESPACE));
    }
}
