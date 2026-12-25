//! The `cursor` target (shell 194): a source cursor theme's SVG cursors
//! (`cursors_scalable/`, as catppuccin-cursors ships them) recoloured to the
//! theme and written as a cursor theme in theming's directory, as hyprcursor,
//! XCursor and SVG cursors, then applied live (`hyprctl setcursor`, dconf's
//! `cursor-theme`). Two slots, `spectra-cursor-a` and `-b`: each render
//! fills the one not in use and switches to it, so nothing Hyprland or an
//! app may be reading is rewritten, and the new name makes GTK reload; the
//! link `spectra-cursor` names the current one for `XCURSOR_THEME`. Home
//! Manager links the three names into `~/.local/share/icons` (theming never
//! writes there). Here only the names, the config and the colour map; the
//! service reads the source and writes the files.

use std::path::PathBuf;

use serde::Deserialize;

pub const TARGET: &str = "cursor";
/// The link to the slot in use, and the stem of the slots' names.
pub const THEME: &str = "spectra-cursor";
pub const SLOTS: [&str; 2] = ["a", "b"];
/// Where the themes go, relative to theming's directory.
pub const ICONS: &str = "share/icons";
pub const DEFAULT_SIZE: u32 = 24;

#[derive(Deserialize, Debug, Clone, PartialEq, Default, schemars::JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Cursor {
    /// The cursor theme to recolour: its folder, with SVG cursors in
    /// `cursors_scalable/` (catppuccin-cursors, any flavour). Needed by the
    /// `cursor` target. Home Manager: Stylix's cursor.
    pub source: Option<PathBuf>,
    /// The cursor size in px (Hyprland's; the XCursor files hold it, 1.5×
    /// and 2×). Default 24; Home Manager: Stylix's.
    #[schemars(range(min = 8, max = 256))]
    pub size: Option<u32>,
    /// The cursor theme Hyprland gets back at `off` and a revert (a name for
    /// `hyprctl setcursor`); none: Hyprland keeps theming's until its
    /// restart. Home Manager: Stylix's cursor name.
    #[schemars(length(min = 1, max = 128))]
    pub fallback: Option<String>,
    /// The hyprctl command. Default: `hyprctl` from PATH.
    pub hyprctl: Option<String>,
}

impl Cursor {
    pub fn size(&self) -> u32 {
        self.size.unwrap_or(DEFAULT_SIZE)
    }

    pub fn hyprctl(&self) -> Vec<String> {
        vec![self.hyprctl.clone().unwrap_or_else(|| "hyprctl".into())]
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.size.is_some_and(|s| !(8..=256).contains(&s)) {
            return Err("cursor.size: 8 to 256".into());
        }
        if let Some(f) = &self.fallback
            && !theme_name(f)
        {
            return Err("cursor.fallback: a cursor theme name".into());
        }
        Ok(())
    }
}

/// A theme name `hyprctl setcursor` and dconf take as one word.
fn theme_name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 128
        && !s.starts_with('.')
        && s.chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | '.' | '+'))
}

/// `spectra-cursor-a`.
pub fn slot_theme(slot: &str) -> String {
    format!("{THEME}-{slot}")
}

/// `share/icons/spectra-cursor-a`.
pub fn slot_dir(slot: &str) -> String {
    format!("{ICONS}/{}", slot_theme(slot))
}

/// `share/icons/spectra-cursor`, the link to the slot in use.
pub fn link() -> String {
    format!("{ICONS}/{THEME}")
}

/// The other slot.
pub fn other(slot: &str) -> &'static str {
    if slot == SLOTS[0] { SLOTS[1] } else { SLOTS[0] }
}

/// A file of a slot or the link: `manifest.hl`, `index.theme`,
/// `hyprcursors/<shape>.hlc`, `cursors/<name>`,
/// `cursors_scalable/<shape>/<file>` and the links
/// `cursors_scalable/<alias>`; plain names, nothing else.
pub fn is_file(f: &str) -> bool {
    if f == link() {
        return true;
    }
    let Some(rest) = SLOTS.iter().find_map(|s| {
        f.strip_prefix(&slot_dir(s))
            .and_then(|r| r.strip_prefix('/'))
    }) else {
        return false;
    };
    let plain = |p: &str| !p.is_empty() && !p.starts_with('.') && !p.contains(['/', '\\']);
    let parts: Vec<&str> = rest.split('/').collect();
    match parts[..] {
        ["manifest.hl" | "index.theme"] => true,
        ["hyprcursors", n] => plain(n) && n.ends_with(".hlc"),
        ["cursors" | "cursors_scalable", n] => plain(n),
        ["cursors_scalable", s, n] => plain(s) && plain(n),
        _ => false,
    }
}

/// Catppuccin's colours (every flavour; the shapes are Volantes') → the
/// theme colour each becomes. CK1: the body the background, the outline the
/// text, the spinner and the help badge the accent; the other badges keep
/// their meaning (red for no, green for copy).
const MAP: [(&[&str], &str); 9] = [
    (
        &["#24273a", "#1e1e2e", "#303446", "#eff1f5", "#232627"],
        "base00",
    ),
    (&["#cad3f5", "#cdd6f4", "#c6d0f5", "#4c4f69"], "base05"),
    (&["#b7bdf8", "#b4befe", "#babbf1", "#7287fd"], "primary"),
    (&["#8aadf4", "#89b4fa", "#8caaee", "#1e66f5"], "primary"),
    (&["#ed8796", "#f38ba8", "#e78284", "#d20f39"], "base08"),
    (&["#ee99a0", "#eba0ac", "#ea999c", "#e64553"], "base08"),
    (&["#f5a97f", "#fab387", "#ef9f76", "#fe640b"], "base09"),
    (&["#c6a0f6", "#cba6f7", "#ca9ee6", "#8839ef"], "base0E"),
    (&["#a6da95", "#a6e3a1", "#a6d189", "#40a02b"], "base0B"),
];

/// The theme colours the map uses, for the render key.
pub fn colours() -> Vec<&'static str> {
    let mut v: Vec<&str> = MAP.iter().map(|(_, c)| *c).collect();
    v.dedup();
    v
}

fn tag_of(hex: &str) -> Option<&'static str> {
    MAP.iter()
        .find(|(from, _)| from.iter().any(|f| f.eq_ignore_ascii_case(hex)))
        .map(|(_, to)| *to)
}

/// An SVG with the source's known `#rrggbb` values as theme tags
/// (`{{base00}}`), ready for `render::render`. Other colours (the shadow's
/// black, the hidden hotspot marker) stay as they are.
pub fn template(svg: &str) -> String {
    let b = svg.as_bytes();
    let mut out = String::with_capacity(svg.len());
    let mut last = 0;
    let mut i = 0;
    while i < b.len() {
        let hex6 = b[i] == b'#'
            && i + 7 <= b.len()
            && b[i + 1..i + 7].iter().all(u8::is_ascii_hexdigit)
            && b.get(i + 7).is_none_or(|c| !c.is_ascii_alphanumeric());
        if hex6 && let Some(tag) = tag_of(&svg[i..i + 7]) {
            out.push_str(&svg[last..i]);
            out.push_str("{{");
            out.push_str(tag);
            out.push_str("}}");
            i += 7;
            last = i;
            continue;
        }
        i += 1;
    }
    out.push_str(&svg[last..]);
    out
}

/// The XCursor sizes for a cursor size: it, 1.5× and 2× (scaled outputs).
pub fn xcursor_sizes(size: u32) -> Vec<u32> {
    let mut v = vec![size, size * 3 / 2, size * 2];
    v.dedup();
    v
}

#[cfg(test)]
mod tests;
