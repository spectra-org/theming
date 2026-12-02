//! Makes a compiled userstyle win as a user sheet. Stylus adds styles as the
//! page's last author sheet; a user sheet's normal declarations lose to every
//! author rule, its `!important` ones win over all of them (CSS cascade,
//! checked in Zen). So every declaration in a style rule gets `!important`;
//! `@keyframes`, `@font-face` and the like stay as they are (`!important` is
//! invalid there), and `@import`s go: the sheet never loads anything.

/// At-rules whose block holds rules (recursed into).
const GROUPS: [&str; 7] = [
    "media",
    "supports",
    "-moz-document",
    "document",
    "container",
    "layer",
    "scope",
];

pub fn rewrite(css: &str) -> String {
    let mut out = String::with_capacity(css.len() + css.len() / 4);
    rules(css.as_bytes(), &mut 0, &mut out);
    out
}

/// Skips a comment or string at `i`, copying it; false when there is none.
fn skip(s: &[u8], i: &mut usize, out: &mut String) -> bool {
    let start = *i;
    match s[*i] {
        b'/' if s.get(*i + 1) == Some(&b'*') => {
            *i += 2;
            while *i < s.len() && !(s[*i] == b'*' && s.get(*i + 1) == Some(&b'/')) {
                *i += 1;
            }
            *i = (*i + 2).min(s.len());
        }
        q @ (b'"' | b'\'') => {
            *i += 1;
            while *i < s.len() && s[*i] != q {
                *i += if s[*i] == b'\\' { 2 } else { 1 };
            }
            *i = (*i + 1).min(s.len());
        }
        _ => return false,
    }
    out.push_str(&String::from_utf8_lossy(&s[start..*i]));
    true
}

/// Reads up to (not including) one of `stops` at nesting depth 0 of `()`/`[]`.
fn until(s: &[u8], i: &mut usize, stops: &[u8]) -> String {
    let mut out = String::new();
    let mut depth = 0usize;
    while *i < s.len() {
        if skip(s, i, &mut out) {
            continue;
        }
        let c = s[*i];
        if depth == 0 && stops.contains(&c) {
            break;
        }
        match c {
            b'(' | b'[' => depth += 1,
            b')' | b']' => depth = depth.saturating_sub(1),
            _ => {}
        }
        let start = *i;
        *i += 1;
        while *i < s.len() && (s[*i] & 0xC0) == 0x80 {
            *i += 1;
        }
        out.push_str(&String::from_utf8_lossy(&s[start..*i]));
    }
    out
}

/// A prelude without the comments and spaces before it.
fn head(prelude: &str) -> &str {
    let mut p = prelude.trim_start();
    while let Some(rest) = p.strip_prefix("/*") {
        p = rest.split_once("*/").map_or("", |(_, r)| r).trim_start();
    }
    p
}

/// A list of rules up to an unmatched `}` (consumed) or the end.
fn rules(s: &[u8], i: &mut usize, out: &mut String) {
    while *i < s.len() {
        let prelude = until(s, i, b"{};");
        let Some(&c) = s.get(*i) else {
            out.push_str(&prelude);
            return;
        };
        *i += 1;
        match c {
            b'}' => {
                out.push_str(&prelude);
                out.push('}');
                return;
            }
            b';' => {
                if !head(&prelude).starts_with("@import") {
                    out.push_str(&prelude);
                    out.push(';');
                }
            }
            _ => {
                out.push_str(&prelude);
                out.push('{');
                if let Some(at) = head(&prelude).strip_prefix('@') {
                    let name = at
                        .split(|c: char| c.is_whitespace() || c == '(' || c == '"')
                        .next()
                        .unwrap_or("");
                    if GROUPS.contains(&name) {
                        rules(s, i, out);
                    } else {
                        verbatim(s, i, out);
                    }
                } else {
                    declarations(s, i, out);
                }
            }
        }
    }
}

/// A block copied as it is, up to its `}` (consumed).
fn verbatim(s: &[u8], i: &mut usize, out: &mut String) {
    let mut depth = 1usize;
    while *i < s.len() {
        if skip(s, i, out) {
            continue;
        }
        let c = s[*i];
        let start = *i;
        *i += 1;
        while *i < s.len() && (s[*i] & 0xC0) == 0x80 {
            *i += 1;
        }
        out.push_str(&String::from_utf8_lossy(&s[start..*i]));
        match c {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return;
                }
            }
            _ => {}
        }
    }
}

/// A style rule's body up to its `}` (consumed); a nested rule recurses.
fn declarations(s: &[u8], i: &mut usize, out: &mut String) {
    while *i < s.len() {
        let decl = until(s, i, b";{}");
        let Some(&c) = s.get(*i) else {
            out.push_str(&important(&decl));
            return;
        };
        *i += 1;
        match c {
            b';' => {
                out.push_str(&important(&decl));
                out.push(';');
            }
            b'}' => {
                out.push_str(&important(&decl));
                out.push('}');
                return;
            }
            _ => {
                // CSS nesting: `decl` was a selector.
                out.push_str(&decl);
                out.push('{');
                declarations(s, i, out);
            }
        }
    }
}

/// `prop: value` with `!important`, unless it has it or is no declaration.
fn important(decl: &str) -> String {
    let body = decl.trim_end();
    let has_colon = until(body.as_bytes(), &mut 0, b":").len() < body.len();
    let compact: String = body.chars().filter(|c| !c.is_whitespace()).collect();
    if !has_colon || compact.to_ascii_lowercase().ends_with("!important") {
        return decl.to_string();
    }
    format!("{body} !important{}", &decl[body.len()..])
}

#[cfg(test)]
mod tests {
    use super::rewrite;

    #[test]
    fn every_declaration_gets_important_once() {
        assert_eq!(
            rewrite(":root { --a: #fff; color: red !important; b: c ! important }"),
            ":root { --a: #fff !important; color: red !important; b: c ! important }"
        );
        assert_eq!(
            rewrite("a{color:red}"),
            "a{color:red !important}",
            "the last one without a semicolon"
        );
    }

    #[test]
    fn groups_are_entered_and_other_at_rules_kept() {
        let css = "/* a */ /* b */\n@-moz-document domain(\"x.org\") {\n  @media (prefers-color-scheme: dark) {\n    a { color: red; }\n  }\n  @keyframes k { from { opacity: 0; } }\n  @font-face { font-family: f; src: url(a;b.woff); }\n}\n";
        assert_eq!(
            rewrite(css),
            "/* a */ /* b */\n@-moz-document domain(\"x.org\") {\n  @media (prefers-color-scheme: dark) {\n    a { color: red !important; }\n  }\n  @keyframes k { from { opacity: 0; } }\n  @font-face { font-family: f; src: url(a;b.woff); }\n}\n"
        );
    }

    #[test]
    fn strings_comments_and_urls_do_not_split() {
        assert_eq!(
            rewrite(
                "a { /* x; } */ background: url(data:image/svg+xml;utf8,<svg>{}</svg>); content: \"a;}\" }"
            ),
            "a { /* x; } */ background: url(data:image/svg+xml;utf8,<svg>{}</svg>) !important; content: \"a;}\" !important }"
        );
    }

    #[test]
    fn imports_go_and_nesting_is_followed() {
        assert_eq!(
            rewrite(
                "@import url(\"https://x/y.css\");\n@charset \"utf-8\";\na { b { c: d } e: f; }"
            ),
            "\n@charset \"utf-8\";\na { b { c: d !important } e: f !important; }"
        );
    }
}
