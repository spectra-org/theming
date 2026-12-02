//! Signal reads in both modes: the template sets surfaces only, Signal keeps
//! its own text colours, so every surface must carry Signal's text of the
//! same theme (WCAG: primary 4.5, secondary 3), and the rules apply only
//! under Signal's theme class of Spectra's mode.

use crate::render::render;

fn theme(base16: [&str; 16], mode: &str) -> spectra_theme_file::ThemeFile {
    let b: serde_json::Map<String, serde_json::Value> = base16
        .iter()
        .enumerate()
        .map(|(i, c)| (format!("base0{i:X}"), (*c).into()))
        .collect();
    spectra_theme_file::ThemeFile::parse(
        &serde_json::json!({"version": 1, "mode": mode, "base16": b}).to_string(),
    )
    .unwrap()
}

const MACCHIATO: [&str; 16] = [
    "#24273a", "#363a4f", "#494d64", "#6e738d", "#a5adcb", "#cad3f5", "#f4dbd6", "#b7bdf8",
    "#ed8796", "#f5a97f", "#eed49f", "#a6da95", "#8bd5ca", "#8aadf4", "#c6a0f6", "#f0c6c6",
];
const LATTE: [&str; 16] = [
    "#eff1f5", "#e6e9ef", "#ccd0da", "#bcc0cc", "#acb0be", "#4c4f69", "#dc8a78", "#7287fd",
    "#d20f39", "#fe640b", "#df8e1d", "#40a02b", "#179299", "#1e66f5", "#8839ef", "#dd7878",
];
/// A grey wallpaper scheme (the shape your wallpaper gives), dark and light.
const GREY_DARK: [&str; 16] = [
    "#252b2c", "#303636", "#3b4142", "#899393", "#bec8c8", "#dde4e4", "#e9efef", "#f4fafa",
    "#ffb4ab", "#e2c28c", "#e2d8a2", "#93dca9", "#b1cccd", "#b1cccd", "#b6c7ea", "#e688af",
];
const GREY_LIGHT: [&str; 16] = [
    "#f4fbfb", "#e9efef", "#dee5e5", "#6f7979", "#3f4949", "#171d1e", "#2b3131", "#0b1515",
    "#ba1a1a", "#7a5900", "#6b5f10", "#256a3f", "#4a6364", "#4a6364", "#4b5c92", "#8b4a62",
];

fn luminance(hex: &str) -> f64 {
    let c = |i: usize| {
        let v = f64::from(u8::from_str_radix(&hex[i..i + 2], 16).unwrap()) / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * c(1) + 0.7152 * c(3) + 0.0722 * c(5)
}

fn contrast(a: &str, b: &str) -> f64 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

fn value(body: &str, prop: &str) -> Option<String> {
    let v = body.lines().find_map(|l| l.trim().strip_prefix(prop))?;
    Some(
        v.trim()
            .trim_end_matches(';')
            .trim_end_matches("!important")
            .trim()
            .to_string(),
    )
}

/// Each rule's selector, background and own text colour (if it sets one).
fn backgrounds(css: &str) -> Vec<(String, String, Option<String>)> {
    css.split('}')
        .filter_map(|rule| {
            let (sel, body) = rule.split_once('{')?;
            let bg = value(body, "background-color:")?;
            Some((sel.trim().to_string(), bg, value(body, "color:")))
        })
        .collect()
}

#[test]
fn signal_reads_in_both_modes() {
    let tpl = super::builtin("signal").unwrap().template;
    // Signal's own text: body and secondary text in each theme (its manifest.css).
    let cases = [
        ("dark", MACCHIATO, "#e9e9e9", "#b9b9b9"),
        ("dark", GREY_DARK, "#e9e9e9", "#b9b9b9"),
        ("light", LATTE, "#1b1b1b", "#5e5e5e"),
        ("light", GREY_LIGHT, "#1b1b1b", "#5e5e5e"),
    ];
    for (mode, b16, text, secondary) in cases {
        let css = render(&tpl, &theme(b16, mode)).unwrap();
        let other = if mode == "dark" { "light" } else { "dark" };
        assert!(css.contains(&format!(":root .{mode}-theme .NavTabs {{")));
        assert!(
            css.starts_with(&format!("/* spectra-mode: {mode} */")),
            "the loader sets Signal's system theme"
        );
        assert!(
            !css.contains(&format!(".{other}-theme")),
            "{mode}: no rule for Signal's other theme"
        );
        let bgs = backgrounds(&css);
        assert!(bgs.len() > 40, "{mode}: read the surfaces");
        for (sel, bg, own) in bgs {
            // Signal's buttons have white text in both themes: the template sets its own.
            if sel.contains(".module-Button") {
                assert!(own.is_some(), "{mode}: {sel} sets its text colour");
            }
            let text = own.as_deref().unwrap_or(text);
            assert!(
                contrast(&bg, text) >= 4.5,
                "{mode} {}: {sel}: {bg} under {text}: {:.2}",
                b16[0],
                contrast(&bg, text)
            );
            // Buttons carry icons in the primary colour, no secondary text.
            assert!(
                sel.contains("Button") || contrast(&bg, secondary) >= 3.0,
                "{mode} {}: {sel}: {bg} under {secondary}: {:.2}",
                b16[0],
                contrast(&bg, secondary)
            );
        }
    }
}
