//! Proton Mail's message bodies. Proton writes each mail into an
//! `about:blank` iframe with `document.write`, which gives that document the
//! page's URL, so the proton style's own `@-moz-document` reaches it (checked
//! in Zen). Catppuccin's style leaves mails as sent (it even sets the iframe
//! to `color-scheme: light`); this adds Spectra's rules for them, inside the
//! style's own sites only and only under Proton's `#proton-root`.

use std::collections::BTreeMap;

use serde::Deserialize;

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, serde::Serialize, schemars::JsonSchema,
)]
#[serde(rename_all = "lowercase")]
pub enum Mail {
    /// Every mail's colours mapped onto Spectra's (white → background,
    /// black → text, hues kept, images toned back), like Dark Reader's
    /// filter mode: readable whatever colours the sender set.
    Filter,
    /// Spectra's colours only where the mail sets none; mails with their
    /// own backgrounds stay as sent, and its own dark-mode CSS never fires
    /// (the frame is light): the mail looks as designed.
    #[default]
    Theme,
    /// As sent (Catppuccin's choice): light.
    Original,
}

/// The styles this applies to.
pub const STYLES: [&str; 1] = ["proton"];

/// The prelude of the style's first `@-moz-document` (its sites).
pub fn sites(style: &str) -> Option<&str> {
    let start = style.find("@-moz-document")?;
    let rest = &style[start..];
    let (mut depth, mut quote) = (0usize, None);
    for (i, c) in rest.char_indices() {
        match (quote, c) {
            (Some(q), _) if c == q => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'') => quote = Some(c),
            (None, '(') => depth += 1,
            (None, ')') => depth = depth.saturating_sub(1),
            (None, '{') if depth == 0 => return Some(rest[..i].trim_end()),
            _ => {}
        }
    }
    None
}

fn rgb(hex: &str) -> [f64; 3] {
    let c = |i: usize| f64::from(u8::from_str_radix(&hex[i..i + 2], 16).unwrap_or(0)) / 255.0;
    [c(1), c(3), c(5)]
}

/// `hue-rotate(180deg)` as CSS Filter Effects defines it.
const HUE_180: [[f64; 3]; 3] = [
    [-0.574, 1.43, 0.144],
    [0.426, 0.43, 0.144],
    [0.426, 1.43, -0.856],
];

/// An SVG colour matrix: white → `base`, black → `text`, per channel; dark
/// themes also turn hues back round (inverting the lightness flips them).
fn matrix(base: &str, text: &str, dark: bool) -> String {
    let (b, t) = (rgb(base), rgb(text));
    let mut rows = Vec::new();
    for c in 0..3 {
        let k = b[c] - t[c];
        let row: [f64; 3] = if dark {
            HUE_180[c].map(|v| v * k)
        } else {
            let mut r = [0.0; 3];
            r[c] = k;
            r
        };
        rows.push(format!(
            "{:.4} {:.4} {:.4} 0 {:.4}",
            row[0], row[1], row[2], t[c]
        ));
    }
    rows.push("0 0 0 1 0".into());
    let values = rows.join(" ");
    format!(
        "url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg'%3E%3Cfilter id='m' \
         color-interpolation-filters='sRGB'%3E%3CfeColorMatrix type='matrix' values='{values}'/%3E\
         %3C/filter%3E%3C/svg%3E#m\")"
    )
}

/// The CSS for `mode`, or nothing for `Original` or without the colours.
pub fn rules(
    mode: Mail,
    sites: &str,
    colours: &BTreeMap<&str, String>,
    accent: &str,
    dark: bool,
) -> Option<String> {
    let (base, text) = (colours.get("base")?, colours.get("text")?);
    let link = colours.get(accent)?;
    let scheme = if dark { "dark" } else { "light" };
    // `theme` keeps the mail as designed: a light frame, so its own
    // `@media (prefers-color-scheme: dark)` never fires.
    let frame = if mode == Mail::Theme { "light" } else { scheme };
    let mut css = format!(
        "{sites} {{\n\
         .message-content, .message-content .bg-norm {{ background-color: {base} !important; }}\n\
         .message-content .message-iframe iframe {{ color-scheme: {frame}; background-color: {base} !important; }}\n\
         html:has(> body > #proton-root) {{ color-scheme: {scheme}; }}\n\
         html:has(> body > #proton-root), html:has(> body > #proton-root) > body {{ background-color: {base} !important; color: {text} !important; }}\n\
         #proton-root.proton-plain-text, #proton-root.proton-plain-text :not(a) {{ background-color: transparent; color: {text} !important; }}\n"
    );
    match mode {
        Mail::Original => return None,
        Mail::Theme => css.push_str(&format!(
            "#proton-root {{ color: {text}; }}\n\
             #proton-root a:not([style*=\"color\"]) {{ color: {link}; }}\n"
        )),
        Mail::Filter => {
            // The filter's input is the mail as sent: black text, no backdrop
            // (the body's Spectra colours would be mapped a second time).
            css.push_str(&format!(
                "#proton-root:not(.proton-plain-text) {{ color: #000; background-color: transparent; filter: {}; }}\n",
                matrix(base, text, dark)
            ));
            if dark {
                // Images back to their own hues, toned between text and background.
                css.push_str(
                    "#proton-root:not(.proton-plain-text) :is(img, video, picture, canvas, \
                     [style*=\"background-image\"], [background]) \
                     { filter: invert(1) hue-rotate(180deg); }\n",
                );
            }
        }
    }
    css.push_str("}\n");
    Some(css)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn colours() -> BTreeMap<&'static str, String> {
        BTreeMap::from([
            ("base", "#24273a".to_string()),
            ("text", "#cad3f5".to_string()),
            ("blue", "#8aadf4".to_string()),
        ])
    }

    #[test]
    fn finds_the_styles_sites() {
        let s = "/* x { */ @-moz-document regexp(\n  \"https://(a|b).proton.me/.{0,9}$\"\n) {\n :root {} }";
        assert_eq!(
            sites(s),
            Some("@-moz-document regexp(\n  \"https://(a|b).proton.me/.{0,9}$\"\n)")
        );
        assert_eq!(sites("a {}"), None);
    }

    #[test]
    fn white_goes_to_the_background_and_black_to_the_text() {
        let m = matrix("#24273a", "#cad3f5", true);
        let values: Vec<f64> = m
            .split("values='")
            .nth(1)
            .unwrap()
            .split('\'')
            .next()
            .unwrap()
            .split(' ')
            .map(|v| v.parse().unwrap())
            .collect();
        let (b, t) = (rgb("#24273a"), rgb("#cad3f5"));
        for c in 0..3 {
            let row = &values[c * 5..c * 5 + 5];
            let white = row[0] + row[1] + row[2] + row[4];
            assert!((white - b[c]).abs() < 0.002, "white → base, channel {c}");
            assert!((row[4] - t[c]).abs() < 0.0001, "black → text");
        }
        assert_eq!(&values[15..], &[0.0, 0.0, 0.0, 1.0, 0.0]);
    }

    #[test]
    fn modes() {
        let sites = "@-moz-document domain(\"proton.me\")";
        assert!(rules(Mail::Original, sites, &colours(), "blue", true).is_none());
        let f = rules(Mail::Filter, sites, &colours(), "blue", true).unwrap();
        assert!(f.starts_with(sites) && f.contains("feColorMatrix") && f.contains("invert(1)"));
        assert!(f.contains("iframe { color-scheme: dark; background-color: #24273a !important; }"));
        assert!(f.contains("color: #000; background-color: transparent; filter:"));
        let light = rules(Mail::Filter, sites, &colours(), "blue", false).unwrap();
        assert!(!light.contains("invert(1)") && light.contains("color-scheme: light"));
        let t = rules(Mail::Theme, sites, &colours(), "blue", true).unwrap();
        assert!(t.contains("color: #8aadf4") && !t.contains("filter"));
        // theme: a light frame (the mail's own dark CSS stays off), Spectra's background behind it.
        assert!(
            t.contains("iframe { color-scheme: light; background-color: #24273a !important; }")
        );
        assert_eq!(Mail::default(), Mail::Theme);
        assert!(rules(Mail::Theme, sites, &colours(), "pink", true).is_none());
    }
}
