//! Templates: plain text with `{{tag}}`s, the tinted-theming/Stylix names, so
//! base16 mustache templates work as they are. A colour is a base16 key
//! (`base0D`) or a Spectra role (`primary`), with an optional suffix:
//! `{{base0D}}` `#8aadf4`, `-hex` `8aadf4`, `-hex-r` `8a`, `-rgb-r` `138`,
//! `-dec-r` `0.5412`, and for base16 keys `-ansi` `4` (the terminal palette
//! index, see [`ansi`]). Also `{{scheme-name}}`, `{{scheme-system}}` and `{{mode}}`.
//! Catppuccin's names work too, as `ctp-<name>` (`{{ctp-surface0}}`,
//! `{{ctp-mantle-hex}}`): the zen-web palette from the base16 colours, so a
//! Catppuccin theme for an app becomes a template by its colour names.
//! An unknown tag is an error, so a typo never renders a broken file.

use spectra_theme_file::ThemeFile;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    UnknownTag(String),
    Unclosed,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::UnknownTag(t) => write!(f, "unknown tag {{{{{t}}}}}"),
            Error::Unclosed => write!(f, "a {{{{ without }}}}"),
        }
    }
}

impl std::error::Error for Error {}

fn channel<'a>(hex: &'a str, c: &str) -> Option<&'a str> {
    let i = match c {
        "r" => 1,
        "g" => 3,
        "b" => 5,
        _ => return None,
    };
    hex.get(i..i + 2)
}

/// The terminal palette index of a base16 colour, as the kitty template (and
/// base16-shell) sets the palette: 0-15 plus 16-21 for the six extra colours.
/// Text written with these follows the palette when it changes, scrollback
/// included.
pub fn ansi(base: &str) -> Option<u8> {
    Some(match base {
        "base00" => 0,
        "base08" => 1,
        "base0B" => 2,
        "base0A" => 3,
        "base0D" => 4,
        "base0E" => 5,
        "base0C" => 6,
        "base05" => 7,
        "base03" => 8,
        "base07" => 15,
        "base09" => 16,
        "base0F" => 17,
        "base01" => 18,
        "base02" => 19,
        "base04" => 20,
        "base06" => 21,
        _ => return None,
    })
}

fn colour(theme: &ThemeFile, name: &str) -> Option<String> {
    if let Some(n) = name.strip_prefix(CTP) {
        return crate::web::palette::from_base16(&theme.base16)?
            .get(n)
            .cloned();
    }
    theme
        .base16
        .get(name)
        .or_else(|| theme.colours.get(name))
        .map(|v| v.to_ascii_lowercase())
}

const CTP: &str = "ctp-";

/// A tag's colour name and suffix: `base0D-hex` → (`base0D`, `hex`),
/// `ctp-surface0-rgb-r` → (`ctp-surface0`, `rgb-r`).
fn split(tag: &str) -> Option<(&str, &str)> {
    let skip = if tag.starts_with(CTP) { CTP.len() } else { 0 };
    let i = skip + tag[skip..].find('-')?;
    Some((&tag[..i], &tag[i + 1..]))
}

fn tag(theme: &ThemeFile, tag: &str) -> Option<String> {
    match tag {
        "scheme-name" => return Some(theme.scheme.clone()),
        "scheme-system" => return Some("base16".into()),
        "scheme-author" | "scheme-description" => return Some(String::new()),
        "mode" => return Some(theme.mode.clone()),
        _ => {}
    }
    if let Some(c) = colour(theme, tag) {
        return Some(c);
    }
    let (name, suffix) = split(tag)?;
    if suffix == "ansi" {
        return ansi(name).map(|i| i.to_string());
    }
    let hex = colour(theme, name)?;
    match suffix {
        "hex" => Some(hex[1..].to_string()),
        _ => {
            let (kind, ch) = suffix.split_once('-')?;
            let byte = channel(&hex, ch)?;
            let v = u8::from_str_radix(byte, 16).ok()?;
            match kind {
                "hex" => Some(byte.to_string()),
                "rgb" => Some(v.to_string()),
                "dec" => Some(format!("{:.4}", f64::from(v) / 255.0)),
                _ => None,
            }
        }
    }
}

pub fn render(template: &str, theme: &ThemeFile) -> Result<String, Error> {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let end = after.find("}}").ok_or(Error::Unclosed)?;
        let name = after[..end].trim();
        out.push_str(&tag(theme, name).ok_or_else(|| Error::UnknownTag(name.into()))?);
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn theme() -> ThemeFile {
        let mut t = ThemeFile {
            scheme: "s".into(),
            mode: "dark".into(),
            ..Default::default()
        };
        t.base16.insert("base0D".into(), "#8AADF4".into());
        t.colours.insert("primary".into(), "#112233".into());
        t
    }

    #[test]
    fn tags_and_suffixes() {
        let r = |s: &str| render(s, &theme()).unwrap();
        assert_eq!(r("a {{base0D}} b"), "a #8aadf4 b");
        assert_eq!(r("#{{base0D-hex}}"), "#8aadf4");
        assert_eq!(r("{{ base0D-hex-g }}"), "ad");
        assert_eq!(r("{{base0D-rgb-r}},{{base0D-dec-b}}"), "138,0.9569");
        assert_eq!(
            r("{{primary-hex}} {{scheme-name}} {{mode}}"),
            "112233 s dark"
        );
        assert_eq!(r("no tags"), "no tags");
        assert_eq!(r("colour{{base0D-ansi}} {{base09-ansi}}"), "colour4 16");
    }

    #[test]
    fn catppuccin_names() {
        let mut t = theme();
        let macchiato = [
            "#24273a", "#363a4f", "#494d64", "#6e738d", "#a5adcb", "#cad3f5", "#f4dbd6", "#b7bdf8",
            "#ed8796", "#f5a97f", "#eed49f", "#a6da95", "#8bd5ca", "#8aadf4", "#c6a0f6", "#f0c6c6",
        ];
        for (i, c) in macchiato.iter().enumerate() {
            t.base16.insert(format!("base0{i:X}"), c.to_string());
        }
        let r = |s: &str| render(s, &t).unwrap();
        assert_eq!(r("{{ctp-mantle}} {{ctp-crust-hex}}"), "#1e2030 181926");
        assert_eq!(r("{{ctp-surface0-rgb-r}}"), "54");
        assert_eq!(
            render("{{ctp-nope}}", &t),
            Err(Error::UnknownTag("ctp-nope".into()))
        );
        assert!(
            render("{{ctp-base}}", &theme()).is_err(),
            "no base16: no names"
        );
        assert!(render("{{ctp-base-ansi}}", &t).is_err());
    }

    #[test]
    fn unknown_and_unclosed_fail() {
        assert_eq!(
            render("{{base0X}}", &theme()),
            Err(Error::UnknownTag("base0X".into()))
        );
        assert_eq!(
            render("{{primary-rgb-q}}", &theme()),
            Err(Error::UnknownTag("primary-rgb-q".into()))
        );
        assert_eq!(render("{{base0D", &theme()), Err(Error::Unclosed));
        assert_eq!(
            render("{{primary-ansi}}", &theme()),
            Err(Error::UnknownTag("primary-ansi".into()))
        );
    }
}
