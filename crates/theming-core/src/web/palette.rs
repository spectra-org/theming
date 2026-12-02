//! Catppuccin's 26 names from the 16 base16 colours: the base16 Catppuccin
//! schemes' mapping, the in-between names blended (the nvim target does the
//! same). The shipped scheme gets Catppuccin Macchiato's exact palette.

use std::collections::BTreeMap;

/// The order of Catppuccin's lib (`@catppuccin` in lib/std/v1.less).
pub const NAMES: [&str; 26] = [
    "rosewater",
    "flamingo",
    "pink",
    "mauve",
    "red",
    "maroon",
    "peach",
    "yellow",
    "green",
    "teal",
    "sky",
    "sapphire",
    "blue",
    "lavender",
    "text",
    "subtext1",
    "subtext0",
    "overlay2",
    "overlay1",
    "overlay0",
    "surface2",
    "surface1",
    "surface0",
    "base",
    "mantle",
    "crust",
];

/// Catppuccin Macchiato (MIT, Catppuccin, https://github.com/catppuccin/palette),
/// in `NAMES` order.
const MACCHIATO: [&str; 26] = [
    "#f4dbd6", "#f0c6c6", "#f5bde6", "#c6a0f6", "#ed8796", "#ee99a0", "#f5a97f", "#eed49f",
    "#a6da95", "#8bd5ca", "#91d7e3", "#7dc4e4", "#8aadf4", "#b7bdf8", "#cad3f5", "#b8c0e0",
    "#a5adcb", "#939ab7", "#8087a2", "#6e738d", "#5b6078", "#494d64", "#363a4f", "#24273a",
    "#1e2030", "#181926",
];

fn rgb(hex: &str) -> Option<[u8; 3]> {
    let h = hex.strip_prefix('#')?;
    if h.len() != 6 {
        return None;
    }
    let c = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok();
    Some([c(0)?, c(2)?, c(4)?])
}

/// `a` towards `b` by `t`, per channel, rounded.
fn mix(a: &str, b: &str, t: f64) -> Option<String> {
    let (a, b) = (rgb(a)?, rgb(b)?);
    let ch = |i: usize| {
        let (x, y) = (f64::from(a[i]), f64::from(b[i]));
        (x + (y - x) * t + 0.5).floor() as u8
    };
    Some(format!("#{:02x}{:02x}{:02x}", ch(0), ch(1), ch(2)))
}

/// The palette by name, or None when a base16 colour is missing.
pub fn from_base16(b: &BTreeMap<String, String>) -> Option<BTreeMap<&'static str, String>> {
    let g = |k: &str| b.get(k).map(|v| v.to_ascii_lowercase());
    let (b0, b2, b3, b4) = (g("base00")?, g("base02")?, g("base03")?, g("base04")?);
    let (b5, b6, b8, bc, bd, be, bf) = (
        g("base05")?,
        g("base06")?,
        g("base08")?,
        g("base0C")?,
        g("base0D")?,
        g("base0E")?,
        g("base0F")?,
    );
    // Mantle and crust a step darker than the base: Macchiato's steps for a
    // dark base, Latte's (much smaller) for a light one.
    let light = rgb(&b0)?.iter().map(|&c| u32::from(c)).sum::<u32>()
        > rgb(&b5)?.iter().map(|&c| u32::from(c)).sum::<u32>();
    let (mantle, crust) = if light { (0.04, 0.08) } else { (0.17, 0.33) };
    let p: BTreeMap<&'static str, String> = [
        ("base", b0.clone()),
        ("mantle", mix(&b0, "#000000", mantle)?),
        ("crust", mix(&b0, "#000000", crust)?),
        ("surface0", g("base01")?),
        ("surface1", b2.clone()),
        ("surface2", mix(&b2, &b3, 0.5)?),
        ("overlay0", b3.clone()),
        ("overlay1", mix(&b3, &b4, 0.33)?),
        ("overlay2", mix(&b3, &b4, 0.66)?),
        ("subtext0", b4.clone()),
        ("subtext1", mix(&b4, &b5, 0.5)?),
        ("text", b5),
        ("rosewater", b6.clone()),
        ("lavender", g("base07")?),
        ("red", b8.clone()),
        ("maroon", mix(&b8, &b6, 0.3)?),
        ("peach", g("base09")?),
        ("yellow", g("base0A")?),
        ("green", g("base0B")?),
        ("teal", bc.clone()),
        ("sky", mix(&bc, &bd, 0.3)?),
        ("sapphire", mix(&bc, &bd, 0.6)?),
        ("blue", bd),
        ("mauve", be.clone()),
        ("pink", mix(&be, &bf, 0.5)?),
        ("flamingo", bf),
    ]
    .into_iter()
    .collect();
    let own: BTreeMap<&'static str, String> = NAMES
        .iter()
        .zip(MACCHIATO)
        .map(|(n, c)| (*n, c.to_string()))
        .collect();
    let same = [
        "base", "surface0", "surface1", "overlay0", "subtext0", "text", "red", "blue",
    ]
    .iter()
    .all(|k| p.get(k) == own.get(k));
    Some(if same { own } else { p })
}

/// A CSS filter that paints anything in exactly `hex`, keeping its shape
/// (alpha). Catppuccin's lib has approximate filter chains for its four
/// flavours only; an SVG flood is exact for any colour.
pub fn filter(hex: &str) -> String {
    let h = hex.trim_start_matches('#');
    format!(
        "url(\"data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg'%3E%3Cfilter id='f' \
         color-interpolation-filters='sRGB'%3E%3CfeFlood flood-color='%23{h}'/%3E%3CfeComposite \
         in2='SourceAlpha' operator='in'/%3E%3C/filter%3E%3C/svg%3E#f\")"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base16(hex: [&str; 16]) -> BTreeMap<String, String> {
        (0..16)
            .map(|i| (format!("base0{i:X}"), hex[i].to_string()))
            .collect()
    }

    const SHIPPED: [&str; 16] = [
        "#24273a", "#363a4f", "#494d64", "#6e738d", "#a5adcb", "#cad3f5", "#f4dbd6", "#b7bdf8",
        "#ed8796", "#f5a97f", "#eed49f", "#a6da95", "#8bd5ca", "#8aadf4", "#c6a0f6", "#f0c6c6",
    ];

    #[test]
    fn the_shipped_scheme_is_catppuccin_macchiato_exactly() {
        let p = from_base16(&base16(SHIPPED)).unwrap();
        assert_eq!(p.len(), 26);
        for (n, c) in NAMES.iter().zip(MACCHIATO) {
            assert_eq!(p[n], c, "{n}");
        }
    }

    #[test]
    fn another_scheme_maps_and_blends() {
        let mut s = SHIPPED;
        s[0x0D] = "#ff0000";
        s[0x0C] = "#00ff00";
        let p = from_base16(&base16(s)).unwrap();
        assert_eq!(p["blue"], "#ff0000");
        assert_eq!(p["teal"], "#00ff00");
        assert_eq!(p["sky"], "#4db300");
        assert_eq!(p["mantle"], "#1e2030", "blended: close to Macchiato's");
        assert!(NAMES.iter().all(|n| p[n].len() == 7));
        let mut short = base16(SHIPPED);
        short.remove("base0F");
        assert!(from_base16(&short).is_none());
    }

    /// Catppuccin Latte from its base16 scheme: mantle and crust close to the base.
    #[test]
    fn a_light_scheme_gets_latte_steps() {
        let latte = [
            "#eff1f5", "#e6e9ef", "#ccd0da", "#bcc0cc", "#acb0be", "#4c4f69", "#dc8a78", "#7287fd",
            "#d20f39", "#fe640b", "#df8e1d", "#40a02b", "#179299", "#1e66f5", "#8839ef", "#dd7878",
        ];
        let p = from_base16(&base16(latte)).unwrap();
        assert_eq!(p["mantle"], "#e5e7eb", "Latte's is #e6e9ef");
        assert_eq!(p["crust"], "#dcdee1", "Latte's is #dce0e8");
    }

    #[test]
    fn a_filter_floods_the_exact_colour() {
        let f = filter("#8aadf4");
        assert!(f.starts_with("url(\"data:image/svg+xml,"));
        assert!(f.contains("flood-color='%238aadf4'"));
        assert!(f.ends_with("#f\")"));
    }
}
