//! `spectra-docs`: a built-in style of the `zen-web` target, not a Catppuccin
//! userstyle. Spectra's docs site (147) draws with the scheme's roles as CSS
//! variables (`--primary`, `--surface-container`, …); this sets them from
//! theme.json, so the site recolours live with the desktop. No LESS, no lessc.

use spectra_theme_file::ThemeFile;

pub const STYLE: &str = "spectra-docs";

/// Where the site lives: the published site and a local preview
/// (`spectra-org/spectra-org.github.io/tools/site/serve`, a file). The site marks its root `data-spectra-docs`,
/// so another local page is never touched.
const SITES: &str = r#"domain("spectra-org.github.io"), url-prefix("http://127.0.0.1:"), url-prefix("http://localhost:"), url-prefix("file:///")"#;

fn kebab(role: &str) -> String {
    let mut out = String::new();
    for c in role.chars() {
        if c.is_ascii_uppercase() {
            out.push('-');
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

/// The style's CSS, or None for a theme without colours.
pub fn css(theme: &ThemeFile) -> Option<String> {
    if theme.colours.is_empty() {
        return None;
    }
    let vars: String = theme
        .colours
        .iter()
        .map(|(role, hex)| format!("    --{}: {hex} !important;\n", kebab(role)))
        .collect();
    let scheme = if theme.mode == "light" {
        "light"
    } else {
        "dark"
    };
    Some(format!(
        "@-moz-document {SITES} {{\n  :root[data-spectra-docs] {{\n{vars}    color-scheme: {scheme} !important;\n  }}\n}}\n"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sets_the_sites_role_variables_from_the_theme() {
        let mut t = ThemeFile {
            mode: "light".into(),
            ..Default::default()
        };
        t.colours.insert("primary".into(), "#1e66f5".into());
        t.colours
            .insert("surfaceContainerHigh".into(), "#ccd0da".into());
        let css = css(&t).unwrap();
        assert!(css.starts_with("@-moz-document domain(\"spectra-org.github.io\")"));
        assert!(css.contains(":root[data-spectra-docs] {"));
        assert!(css.contains("--primary: #1e66f5 !important;"));
        assert!(css.contains("--surface-container-high: #ccd0da !important;"));
        assert!(css.contains("color-scheme: light !important;"));
    }

    #[test]
    fn nothing_without_colours() {
        assert!(css(&ThemeFile::default()).is_none());
    }
}
