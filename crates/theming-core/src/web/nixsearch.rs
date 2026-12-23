//! search.nixos.org: what Catppuccin's `nixos-search` style leaves in the
//! site's own colours. That style sets the site's colour variables (both
//! schemes), but the site's light base also has literals (inline code, `pre`,
//! alerts, the navbar links) and variables the style skips (the "show more"
//! bar, selected and hovered items, borders); in a light theme they show.
//! Plain CSS in the style's own sites, every declaration `!important` (a user
//! sheet loses to the page otherwise).

use std::collections::BTreeMap;

pub const STYLE: &str = "nixos-search";

/// The rules, or None when a colour is missing.
pub fn rules(sites: &str, c: &BTreeMap<&str, String>, accent: &str) -> Option<String> {
    let g = |n: &str| c.get(n).map(String::as_str);
    let (base, mantle, text) = (g("base")?, g("mantle")?, g("text")?);
    let (s0, s1, s2) = (g("surface0")?, g("surface1")?, g("surface2")?);
    let (sub1, accent) = (g("subtext1")?, g(accent)?);
    let (red, yellow, peach) = (g("red")?, g("yellow")?, g("peach")?);
    Some(format!(
        "{sites} {{\n\
         :root, :root[data-theme] {{\n\
         --result-item-show-more-background: {base} !important;\n\
         --result-item-show-more-color: {sub1} !important;\n\
         --search-sidebar-container-border-color: {s1} !important;\n\
         --search-result-expanded-tab-border: {s1} !important;\n\
         --hovered-item-background: {s0} !important;\n\
         --selected-item-background: {accent} !important;\n\
         --selected-item-color: {base} !important;\n\
         --button-border-color: {s1} !important;\n\
         --button-active-color: {text} !important;\n\
         --loader-color: {text} !important;\n\
         --problem-severe-background: {red} !important;\n\
         --problem-warning-background: {yellow} !important;\n\
         --orange-75: {peach} !important;\n\
         }}\n\
         body {{ color: {text} !important; background-color: {base} !important; }}\n\
         a, .navbar .nav > li.external > a {{ color: {accent} !important; }}\n\
         a.btn, a.badge {{ color: {text} !important; }}\n\
         code {{ color: {text} !important; background-color: {s0} !important; border-color: {s1} !important; }}\n\
         pre {{ color: {text} !important; background-color: {s0} !important; border-color: {s1} !important; }}\n\
         pre code {{ background-color: transparent !important; border: 0 !important; }}\n\
         input, select, textarea {{ color: {text} !important; background-color: {s0} !important; border-color: {s1} !important; }}\n\
         .badge {{ color: {text} !important; background-color: {s2} !important; }}\n\
         .alert {{ color: {yellow} !important; background-color: {mantle} !important; border-color: {yellow} !important; }}\n\
         .alert h4 {{ color: {yellow} !important; }}\n\
         .alert-error, .alert-error h4 {{ color: {red} !important; }}\n\
         .alert-error {{ border-color: {red} !important; }}\n\
         .alert-info, .alert-info h4 {{ color: {accent} !important; }}\n\
         .alert-info {{ border-color: {accent} !important; }}\n\
         .nav > li > a:focus, .nav > li > a:hover {{ background-color: {s0} !important; }}\n\
         .navbar .nav > li > a {{ color: {sub1} !important; }}\n\
         .navbar .nav > li > a:hover {{ color: {text} !important; background-color: {s0} !important; }}\n\
         .navbar .nav > li.active > a, .navbar .nav > li.active > a:hover {{ color: {base} !important; background-color: {accent} !important; }}\n\
         .navbar .nav > li.external > a {{ color: {accent} !important; }}\n\
         }}\n"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn colours() -> BTreeMap<&'static str, String> {
        [
            "base", "mantle", "text", "surface0", "surface1", "surface2", "subtext1", "red",
            "yellow", "peach", "blue",
        ]
        .into_iter()
        .enumerate()
        .map(|(i, n)| (n, format!("#00000{i:x}")))
        .collect()
    }

    #[test]
    fn colours_what_the_style_leaves_inside_the_sites() {
        let sites = "@-moz-document domain(\"search.nixos.org\")";
        let css = rules(sites, &colours(), "blue").unwrap();
        assert!(css.starts_with(sites));
        for part in [
            "--result-item-show-more-background: #000000",
            "code {",
            "pre {",
            ".alert {",
        ] {
            assert!(css.contains(part), "{part}");
        }
        // Every declaration wins over the page.
        for line in css.lines().filter(|l| l.contains(';')) {
            assert!(
                line.matches(';').count() == line.matches("!important;").count(),
                "{line}"
            );
        }
        assert!(rules(sites, &colours(), "pink").is_none());
    }
}
