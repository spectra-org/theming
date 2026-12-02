//! The Vesktop theme reads in both modes: every text and icon variable
//! Discord uses is set (a missing one keeps Discord's own, white in its dark
//! theme), with WCAG contrast on every background it sits on.

use std::collections::BTreeMap;

use crate::render::render;

fn theme(colours: serde_json::Value, mode: &str) -> spectra_theme_file::ThemeFile {
    spectra_theme_file::ThemeFile::parse(
        &serde_json::json!({"version": 1, "mode": mode, "colours": colours}).to_string(),
    )
    .unwrap()
}

fn dark() -> spectra_theme_file::ThemeFile {
    theme(
        serde_json::from_str(include_str!(
            "../../../../schemes/catppuccin-macchiato.json"
        ))
        .unwrap(),
        "dark",
    )
}

/// Material 3's baseline light scheme, as a light Spectra scheme looks.
fn light() -> spectra_theme_file::ThemeFile {
    let mut c: serde_json::Map<String, serde_json::Value> = serde_json::from_str(include_str!(
        "../../../../schemes/catppuccin-macchiato.json"
    ))
    .unwrap();
    for (k, v) in [
        ("primary", "#6750a4"),
        ("onPrimary", "#ffffff"),
        ("primaryContainer", "#eaddff"),
        ("surface", "#fef7ff"),
        ("surfaceContainerLowest", "#ffffff"),
        ("surfaceContainerLow", "#f7f2fa"),
        ("surfaceContainer", "#f3edf7"),
        ("surfaceContainerHigh", "#ece6f0"),
        ("surfaceContainerHighest", "#e6e0e9"),
        ("onSurface", "#1d1b20"),
        ("onSurfaceVariant", "#49454f"),
        ("outline", "#79747e"),
        ("outlineVariant", "#cac4d0"),
        ("error", "#b3261e"),
        // The accents a light scheme brings, Catppuccin Latte's.
        ("onErrorContainer", "#410e0b"),
        ("red", "#d20f39"),
        ("peach", "#fe640b"),
        ("yellow", "#df8e1d"),
        ("green", "#40a02b"),
        ("teal", "#179299"),
        ("flamingo", "#dd7878"),
        ("secondary", "#625b71"),
        ("tertiary", "#7d5260"),
    ] {
        c.insert(k.into(), v.into());
    }
    theme(serde_json::Value::Object(c), "light")
}

fn vars(css: &str) -> BTreeMap<String, String> {
    css.lines()
        .filter_map(|l| {
            let (k, v) = l.trim().split_once(':')?;
            let v = v
                .trim()
                .trim_end_matches(';')
                .trim_end_matches("!important");
            k.starts_with("--")
                .then(|| (k.to_string(), v.trim().to_string()))
        })
        .collect()
}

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

/// A colour value as Chromium resolves it: `#rrggbb` or
/// `color-mix(in srgb, #a P%, #b)`.
fn resolve(v: &str) -> String {
    let Some(args) = v
        .strip_prefix("color-mix(in srgb, ")
        .and_then(|a| a.strip_suffix(')'))
    else {
        return v.to_string();
    };
    let (first, b) = args.split_once(", ").unwrap();
    let (a, pct) = first.split_once(' ').unwrap();
    let p = pct.trim_end_matches('%').parse::<f64>().unwrap() / 100.0;
    let ch = |h: &str, i: usize| f64::from(u8::from_str_radix(&h[i..i + 2], 16).unwrap());
    let mix = |i| (ch(a, i) * p + ch(b, i) * (1.0 - p)).round() as u8;
    format!("#{:02x}{:02x}{:02x}", mix(1), mix(3), mix(5))
}

fn contrast(a: &str, b: &str) -> f64 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// Body text: WCAG AA 4.5. Muted text and icons: 3 (large text, non-text).
const TEXT: [&str; 12] = [
    "--text-normal",
    "--text-default",
    "--text-primary",
    "--text-strong",
    "--header-primary",
    "--interactive-hover",
    "--interactive-active",
    "--interactive-text-hover",
    "--interactive-text-active",
    "--input-text-default",
    "--control-secondary-text-default",
    "--button-outline-primary-text",
];
const MUTED: [&str; 18] = [
    "--text-secondary",
    "--text-subtle",
    "--text-muted",
    "--text-tertiary",
    "--chat-text-muted",
    "--header-secondary",
    "--header-muted",
    "--interactive-normal",
    "--interactive-text-default",
    "--interactive-icon-default",
    "--channels-default",
    "--channel-icon",
    "--icon-default",
    "--icon-strong",
    "--icon-subtle",
    "--icon-muted",
    "--input-placeholder-text-default",
    "--channel-text-area-placeholder",
];
const BACKGROUNDS: [&str; 14] = [
    "--background-primary",
    "--background-secondary",
    "--background-tertiary",
    "--background-floating",
    "--background-base-lowest",
    "--background-base-lower",
    "--background-base-low",
    "--background-surface-high",
    "--background-surface-higher",
    "--background-surface-highest",
    "--chat-background",
    "--card-background-default",
    "--input-background-default",
    "--modal-background",
];

#[test]
fn every_text_colour_reads_on_every_background_in_both_modes() {
    let template = super::builtin("vesktop").unwrap().template;
    for (mode, t) in [("dark", dark()), ("light", light())] {
        let v = vars(&render(&template, &t).unwrap());
        for (names, min) in [(&TEXT[..], 4.5), (&MUTED[..], 3.0)] {
            for fg in names {
                let f = v.get(*fg).unwrap_or_else(|| panic!("{mode}: {fg} unset"));
                for bg in BACKGROUNDS {
                    let b = v.get(bg).unwrap_or_else(|| panic!("{mode}: {bg} unset"));
                    let r = contrast(f, b);
                    assert!(r >= min, "{mode}: {fg} {f} on {bg} {b}: {r:.2} < {min}");
                }
            }
        }
        let p = &v["--control-primary-background-default"];
        let r = contrast(&v["--control-primary-text-default"], p);
        assert!(r >= 4.5, "{mode}: button text on primary: {r:.2}");
    }
}

/// Code blocks and inline code: plain text and highlight.js tokens read on the
/// block background in both modes (comments are allowed 3), and the token
/// classes Discord emits have rules using them.
#[test]
fn code_blocks_read_in_both_modes() {
    const TOKENS: [&str; 11] = [
        "keyword", "string", "number", "title", "attr", "built-in", "variable", "meta", "name",
        "addition", "deletion",
    ];
    let template = super::builtin("vesktop").unwrap().template;
    for (mode, t) in [("dark", dark()), ("light", light())] {
        let css = render(&template, &t).unwrap();
        let v = vars(&css);
        let get = |k: &str| resolve(v.get(k).unwrap_or_else(|| panic!("{mode}: {k} unset")));
        let bg = &get("--spectra-code-bg");
        let mut checks = vec![("--spectra-code-fg".to_string(), 4.5)];
        checks.push(("--spectra-hljs-comment".into(), 3.0));
        checks.extend(TOKENS.iter().map(|k| (format!("--spectra-hljs-{k}"), 4.5)));
        for (name, min) in checks {
            let f = &get(&name);
            let r = contrast(f, bg);
            assert!(
                r >= min,
                "{mode}: {name} {f} on code bg {bg}: {r:.2} < {min}"
            );
        }
        for sel in [
            ".hljs {",
            "pre code,",
            "code.inline,",
            ".hljs-keyword,",
            ".hljs-comment,",
            ".hljs-string,",
            ".hljs-number,",
            ".hljs-title,",
            ".hljs-attr,",
            ".hljs-built_in,",
        ] {
            assert!(css.contains(sel), "{mode}: no rule for {sel}");
        }
        // Plain text, punctuation, an unhighlighted block and inline code all
        // take the base05 text colour with a selector that beats Discord's.
        for sel in [
            "[class*=\"markup\"] code *,",
            "[class*=\"markup\"] code,",
            "pre code *,",
            ".hljs span:not([class*=\"hljs-\"]),",
            ".hljs .hljs-punctuation,",
            ".hljs .hljs-operator,",
        ] {
            assert!(css.contains(sel), "{mode}: no plain-text rule for {sel}");
        }
        let plain = css.split("[class*=\"markup\"] pre,").nth(1).unwrap();
        let plain = &plain[..plain.find('}').unwrap()];
        assert!(
            plain.contains("color: var(--spectra-code-fg) !important"),
            "{mode}: plain-text rule must use the code text colour"
        );
        assert!(
            contrast(&get("--spectra-code-fg"), bg) >= 4.5,
            "{mode}: plain code text"
        );
        assert_eq!(&v["--background-code"], bg, "{mode}: --background-code");
    }
}

/// A tiny cascade over the rendered sheet: enough selector syntax for the
/// code rules (types, classes, `[class*=..]`, `:not([class*=..])`, `:root`,
/// descendant combinators), specificity then source order, all `!important`.
mod cascade {
    pub struct Node {
        pub tag: &'static str,
        pub classes: Vec<&'static str>,
        pub root: bool,
    }

    pub fn node(tag: &'static str, classes: &[&'static str]) -> Node {
        Node {
            tag,
            classes: classes.to_vec(),
            root: false,
        }
    }

    type Spec = (u32, u32, u32);

    struct Part {
        tag: Option<String>,
        classes: Vec<String>,
        subs: Vec<(String, bool)>,
        root: bool,
    }

    fn attr(a: &str) -> String {
        a.strip_prefix("[class*=\"")
            .and_then(|x| x.strip_suffix("\"]"))
            .unwrap_or_else(|| panic!("attr {a}"))
            .to_string()
    }

    fn parse_compound(s: &str) -> (Part, Spec) {
        let mut p = Part {
            tag: None,
            classes: vec![],
            subs: vec![],
            root: false,
        };
        let mut spec = (0, 0, 0);
        let mut i = 0;
        let end = |from: usize| {
            s[from..]
                .find(['.', ':', '['])
                .map_or(s.len(), |n| from + n)
        };
        while i < s.len() {
            let rest = &s[i..];
            if rest.starts_with('*') {
                i += 1;
            } else if rest.starts_with('.') {
                let e = end(i + 1);
                p.classes.push(s[i + 1..e].to_string());
                spec.1 += 1;
                i = e;
            } else if rest.starts_with('[') {
                let e = rest.find(']').unwrap() + i;
                p.subs.push((attr(&s[i..=e]), false));
                spec.1 += 1;
                i = e + 1;
            } else if rest.starts_with(":root") {
                p.root = true;
                spec.1 += 1;
                i += 5;
            } else if rest.starts_with(":not(") {
                let e = rest.find("])").unwrap() + i;
                p.subs.push((attr(&s[i + 5..=e]), true));
                spec.1 += 1;
                i = e + 2;
            } else if rest.starts_with(':') {
                panic!("selector syntax: {s}");
            } else {
                let e = end(i);
                p.tag = Some(s[i..e].to_string());
                spec.2 += 1;
                i = e;
            }
        }
        (p, spec)
    }

    fn matches(p: &Part, n: &Node) -> bool {
        p.tag.as_deref().is_none_or(|t| t == n.tag)
            && p.classes.iter().all(|c| n.classes.contains(&c.as_str()))
            && (!p.root || n.root)
            && p.subs
                .iter()
                .all(|(s, neg)| n.classes.iter().any(|c| c.contains(s.as_str())) != *neg)
    }

    /// `chain` runs from the root down to the element.
    fn selector_matches(parts: &[Part], chain: &[Node]) -> bool {
        let Some((last, rest)) = parts.split_last() else {
            return true;
        };
        let Some((el, anc)) = chain.split_last() else {
            return false;
        };
        matches(last, el)
            && (rest.is_empty() || (1..=anc.len()).any(|k| selector_matches(rest, &anc[..k])))
    }

    /// The winning `!important` value of `prop` for the last node of `chain`.
    pub fn value(css: &str, chain: &[Node], prop: &str) -> Option<String> {
        let mut css = css.to_string();
        while let Some(a) = css.find("/*") {
            let e = css[a..].find("*/").unwrap() + a + 2;
            css.replace_range(a..e, "");
        }
        let mut best: Option<(Spec, usize, String)> = None;
        for (order, block) in css.split('}').enumerate() {
            let Some((sels, body)) = block.split_once('{') else {
                continue;
            };
            let Some(val) = body.split(';').find_map(|d| {
                let (k, v) = d.split_once(':')?;
                (k.trim() == prop && v.contains("!important"))
                    .then(|| v.replace("!important", "").trim().to_string())
            }) else {
                continue;
            };
            for sel in sels.split(',') {
                let parts: Vec<(Part, Spec)> = sel.split_whitespace().map(parse_compound).collect();
                let spec = parts
                    .iter()
                    .fold((0, 0, 0), |a, (_, s)| (a.0 + s.0, a.1 + s.1, a.2 + s.2));
                let ps: Vec<Part> = parts.into_iter().map(|(p, _)| p).collect();
                if selector_matches(&ps, chain)
                    && best.as_ref().is_none_or(|b| (spec, order) >= (b.0, b.1))
                {
                    best = Some((spec, order, val.clone()));
                }
            }
        }
        best.map(|b| b.2)
    }
}

/// Code is self-contained: with Discord's own theme class on the root either
/// way (dark or light, whatever Spectra's mode), the code background and every
/// text colour resolve from Spectra's palette and read on each other, even
/// against Discord-like `!important` rules of a higher weight than a plain
/// class rule.
#[test]
fn code_blocks_are_self_contained_under_either_discord_theme() {
    use cascade::{Node, node, value};
    let template = super::builtin("vesktop").unwrap().template;
    for (mode, t) in [("dark", dark()), ("light", light())] {
        let own = render(&template, &t).unwrap();
        let v = vars(&own);
        let get = |name: &str| resolve(&v[name]);
        for theme_class in ["theme-dark", "theme-light"] {
            let discord = format!(
                ".{theme_class} [class*=\"markup\"] pre code.hljs {{ color: #fff !important; \
                 background: #000 !important; }}\n\
                 .{theme_class} [class*=\"codeContainer\"] {{ background: #000 !important; }}\n\
                 .{theme_class} .hljs .hljs-keyword {{ color: #000 !important; }}\n\
                 .{theme_class} [class*=\"codeContainer\"] a-k {{ color: #000 !important; }}\n"
            );
            let css = format!("{discord}\n{own}");
            let root = || Node {
                tag: "html",
                classes: vec![if theme_class == "theme-dark" {
                    "theme-dark"
                } else {
                    "theme-light"
                }],
                root: true,
            };
            let block = |leaf: Option<Node>| {
                let mut c = vec![
                    root(),
                    node("body", &[]),
                    node("div", &["markup_abc"]),
                    node("pre", &[]),
                    node("div", &["codeContainer_ku1OHH"]),
                    node(
                        "code",
                        &["hljs", "language-nix", "arboriumHighlightReveal_B3IvD9"],
                    ),
                ];
                c.extend(leaf);
                c
            };
            let leaves: [(&str, Option<Node>, f64); 12] = [
                ("code text", None, 4.5),
                ("a-p", Some(node("a-p", &[])), 4.5),
                ("a-v", Some(node("a-v", &[])), 4.5),
                ("a-k", Some(node("a-k", &[])), 4.5),
                ("a-s", Some(node("a-s", &[])), 4.5),
                ("a-c", Some(node("a-c", &[])), 3.0),
                ("a-eb", Some(node("a-eb", &[])), 4.5),
                ("a-other", Some(node("a-zz", &[])), 4.5),
                ("hljs keyword", Some(node("span", &["hljs-keyword"])), 4.5),
                ("hljs comment", Some(node("span", &["hljs-comment"])), 3.0),
                ("hljs plain", Some(node("span", &[])), 4.5),
                ("hljs punct", Some(node("span", &["hljs-punctuation"])), 4.5),
            ];
            for (what, leaf, min) in leaves {
                let chain = block(leaf);
                let at = format!("{mode}/{theme_class}/{what}");
                let bg = (0..chain.len())
                    .rev()
                    .find_map(|k| value(&css, &chain[..=k], "background"))
                    .unwrap_or_else(|| panic!("{at}: no background"));
                assert_eq!(bg, "var(--spectra-code-bg)", "{at}: background");
                let fg = value(&css, &chain, "color").unwrap_or_else(|| panic!("{at}: no colour"));
                let name = fg
                    .strip_prefix("var(")
                    .and_then(|x| x.strip_suffix(')'))
                    .filter(|n| n.starts_with("--spectra-"))
                    .unwrap_or_else(|| panic!("{at}: {fg} is not from the palette"));
                let (f, b) = (get(name), get("--spectra-code-bg"));
                let r = contrast(&f, &b);
                assert!(r >= min, "{at}: {name} {f} on {b}: {r:.2} < {min}");
            }
            let inline = [
                root(),
                node("div", &["markup_abc"]),
                node("code", &["inline"]),
            ];
            for prop in ["background", "color"] {
                let want = if prop == "color" {
                    "var(--spectra-code-fg)"
                } else {
                    "var(--spectra-code-bg)"
                };
                assert_eq!(value(&css, &inline, prop).as_deref(), Some(want));
            }
        }
    }
}
