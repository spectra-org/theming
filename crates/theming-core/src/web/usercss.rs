//! A userstyle's own options (`@var` lines of its `==UserStyle==` block) with
//! their defaults, as LESS variables: what Stylus defines before compiling it.

/// `(name, LESS value)` per `@var`, in order.
pub fn defaults(source: &str) -> Vec<(String, String)> {
    let Some(start) = source.find("==UserStyle==") else {
        return Vec::new();
    };
    let block = &source[start..];
    let block = &block[..block.find("==/UserStyle==").unwrap_or(block.len())];
    block.lines().filter_map(var).collect()
}

/// One `@var <type> <name> <label> <value>` line.
fn var(line: &str) -> Option<(String, String)> {
    let rest = line.trim().strip_prefix("@var")?.trim_start();
    let (kind, rest) = rest.split_once(char::is_whitespace)?;
    let (name, rest) = rest.trim_start().split_once(char::is_whitespace)?;
    let (_label, value) = quoted(rest.trim_start())?;
    let value = value.trim();
    let less = match kind {
        "select" | "dropdown" | "image" => select(value)?,
        "checkbox" => value
            .chars()
            .next()
            .filter(|c| *c == '0' || *c == '1')?
            .into(),
        "range" | "number" => range(value)?,
        "text" => format!("~\"{}\"", quoted(value)?.0.replace('"', "\\\"")),
        "color" => value.trim_matches(['"', '\'']).to_string(),
        _ => return None,
    };
    Some((name.to_string(), less))
}

/// A leading `"…"` or `'…'`: its content and what follows.
fn quoted(s: &str) -> Option<(String, &str)> {
    let q = s.chars().next().filter(|c| *c == '"' || *c == '\'')?;
    let mut out = String::new();
    let mut esc = false;
    for (i, c) in s.char_indices().skip(1) {
        match c {
            _ if esc => {
                // Only an escaped quote loses its backslash; the rest is the value's.
                if c != q {
                    out.push('\\');
                }
                out.push(c);
                esc = false;
            }
            '\\' => esc = true,
            _ if c == q => return Some((out, &s[i + 1..])),
            _ => out.push(c),
        }
    }
    None
}

/// `["a:A", "b:B*"]`: the starred option, else the first; its value before `:`.
fn select(value: &str) -> Option<String> {
    let mut items = Vec::new();
    let mut rest = value.trim_start_matches('[');
    while let Some(i) = rest.find(['"', '\'']) {
        let (s, after) = quoted(&rest[i..])?;
        items.push(s);
        rest = after;
    }
    let pick = items
        .iter()
        .find(|s| s.ends_with('*') || s.split(':').next().is_some_and(|v| v.ends_with('*')))
        .or(items.first())?;
    let v = pick.split(':').next()?.trim_end_matches('*');
    Some(v.to_string())
}

/// `[default, min, max, step, 'unit']`: the default with its unit.
fn range(value: &str) -> Option<String> {
    let inner = value.trim().strip_prefix('[')?.split(']').next()?;
    let parts: Vec<&str> = inner.split(',').map(str::trim).collect();
    let n = parts.first().filter(|p| p.parse::<f64>().is_ok())?;
    let unit = parts
        .get(4)
        .map(|u| u.trim_matches(['"', '\'']))
        .unwrap_or("");
    Some(format!("{n}{unit}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const META: &str = r#"/* ==UserStyle==
@name Proton Catppuccin
@preprocessor less
@var select lightFlavor "Light Flavor" ["latte:Latte*", "frappe:Frappé", "macchiato:Macchiato", "mocha:Mocha"]
@var select accentColor "Accent" ["rosewater:Rosewater", "mauve:Mauve*", "subtext0:Gray"]
@var checkbox zen "Zen Mode" 1
@var range bg-blur "Background Blur" [20, 0, 100, 1, 'px']
@var range bg-opacity "Background Opacity" [0.2 , -0.05 , 1 , 0.05]
@var text urls "URL(s) for Syncthing" "127\.0\.0\.1\:8384,localhost\:8384"
==/UserStyle== */
@var select notMeta "x" ["a:A*"]
"#;

    #[test]
    fn reads_every_kind_with_its_default() {
        assert_eq!(
            defaults(META),
            vec![
                ("lightFlavor".into(), "latte".into()),
                ("accentColor".into(), "mauve".into()),
                ("zen".into(), "1".into()),
                ("bg-blur".into(), "20px".into()),
                ("bg-opacity".into(), "0.2".into()),
                (
                    "urls".into(),
                    r#"~"127\.0\.0\.1\:8384,localhost\:8384""#.into()
                ),
            ]
        );
    }

    #[test]
    fn first_option_without_a_star_and_nothing_without_a_block() {
        let s = "/* ==UserStyle==\n@var select a \"A\" [\"x:X\", \"y:Y\"]\n==/UserStyle== */";
        assert_eq!(defaults(s), vec![("a".into(), "x".into())]);
        assert!(defaults("a { color: red }").is_empty());
    }
}
