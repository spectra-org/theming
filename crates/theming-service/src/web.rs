//! The zen-web target's render: each style's LESS (spectra_theming_core::web)
//! through lessc, then the sheet. A style that fails is left out (logged);
//! the others still render. The styles not compiled before run side by side.
//! `spectra-docs` is built in (web::docs): no LESS.

use std::cell::RefCell;
use std::collections::BTreeMap;

use spectra_theme_file::ThemeFile;
use spectra_theming_core::manifest::hash;
use spectra_theming_core::web::{self, Spec};

use crate::reload::Runner;

/// Kept at most; then the cache starts over.
const CACHE_MAX: usize = 64;

thread_local! {
    /// Compiled CSS by its LESS source (which carries the colours): a picture
    /// hovered again, or the pick of a previewed one, runs no lessc. Per
    /// thread: `serve` renders on one.
    static CACHE: RefCell<BTreeMap<String, String>> = const { RefCell::new(BTreeMap::new()) };
}

/// One style before compiling: its LESS and what follows the CSS.
struct Prepared {
    key: String,
    src: String,
    extra: Option<String>,
}

fn prepare(
    spec: &Spec,
    style: &str,
    theme: &ThemeFile,
    argv: &[String],
) -> Result<Prepared, String> {
    let path = web::style_path(spec, style);
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let src = web::source(spec, style, &text, theme).ok_or("the theme has no base16")?;
    Ok(Prepared {
        key: hash(&format!("{}\n{src}", argv.join(" "))),
        extra: web::extra(spec, style, &text, theme),
        src,
    })
}

fn cached(key: &str) -> Option<String> {
    CACHE.with(|c| c.borrow().get(key).cloned())
}

fn remember(key: &str, css: &str) {
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() >= CACHE_MAX {
            c.clear();
        }
        c.insert(key.to_string(), css.to_string());
    });
}

pub fn render(spec: &Spec, theme: &ThemeFile, run: &dyn Runner) -> Result<String, String> {
    let argv = vec![spec.lessc.to_string_lossy().into_owned(), "-".into()];
    let prepared: Vec<_> = spec
        .styles
        .iter()
        .map(|s| match s.as_str() {
            web::docs::STYLE => Err("built in".into()),
            _ => prepare(spec, s, theme, &argv),
        })
        .collect();
    // The styles lessc has to compile, side by side; the rest from the cache.
    let fresh: BTreeMap<usize, Result<String, String>> = std::thread::scope(|s| {
        let jobs: Vec<_> = prepared
            .iter()
            .enumerate()
            .filter_map(|(i, p)| p.as_ref().ok().map(|p| (i, p)))
            .filter(|(_, p)| cached(&p.key).is_none())
            .map(|(i, p)| (i, s.spawn(|| run.filter(&argv, &p.src))))
            .collect();
        jobs.into_iter()
            .map(|(i, j)| {
                let r = j
                    .join()
                    .unwrap_or_else(|_| Err("lessc thread failed".into()));
                (i, r)
            })
            .collect()
    });
    let mut compiled = Vec::new();
    for (i, (style, p)) in spec.styles.iter().zip(prepared).enumerate() {
        // Spectra's own style: plain CSS from the theme's roles.
        if style == web::docs::STYLE {
            match web::docs::css(theme) {
                Some(css) => compiled.push((style.clone(), css)),
                None => eprintln!("theming: zen-web: {style}: the theme has no colours"),
            }
            continue;
        }
        let one = p.and_then(|p| {
            let css = match fresh.get(&i) {
                Some(r) => r.clone()?,
                None => cached(&p.key).ok_or("not compiled")?,
            };
            remember(&p.key, &css);
            Ok(match p.extra {
                Some(extra) => format!("{css}\n{extra}"),
                None => css,
            })
        });
        match one {
            Ok(css) => compiled.push((style.clone(), css)),
            Err(e) => eprintln!("theming: zen-web: {style}: {e}"),
        }
    }
    if compiled.is_empty() && !spec.styles.is_empty() {
        return Err("no style compiled".into());
    }
    Ok(web::sheet(&compiled, &theme.mode))
}

#[cfg(test)]
mod tests;
