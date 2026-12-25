//! `status`, `render`, `electron` and `after-switch`.

use std::path::PathBuf;

use anyhow::{Context, bail};
use spectra_theming_core::render::render as render_one;
use spectra_theming_core::{icons, kvantum, palette, risk, targets};

use spectra_theming_core::config;
use spectra_theming_core::paths::Env;

use crate::engine::Engine;
use crate::out::Out;
use crate::serve::read_theme;

pub fn status(out: &Out) {
    let m = out.manifest();
    println!("directory: {}", out.root().display());
    println!(
        "state: {}",
        if out.is_off() {
            "off (paused)"
        } else {
            "following"
        }
    );
    if m.files.is_empty() {
        println!("files: none");
    }
    for e in &m.files {
        println!(
            "  {:<10} {:<28} {:?}, {}",
            e.target,
            e.file,
            e.kind,
            risk::describe(&e.target)
        );
    }
    for l in &m.links {
        println!(
            "  {:<10} old link {} -> {} (goes at the next pass)",
            l.target,
            l.path.display(),
            l.file
        );
    }
    for s in &m.settings {
        let prior = s.prior.as_deref().unwrap_or("unset");
        println!(
            "  {:<10} {} = {} (yours: {prior}; {})",
            s.target,
            s.key,
            s.value,
            risk::describe(&s.target)
        );
    }
    if let Some(c) = &m.cursor {
        println!(
            "  {:<10} share/icons/spectra-cursor -> {} ({} files, size {}; {})",
            spectra_theming_core::cursor::TARGET,
            spectra_theming_core::cursor::slot_theme(&c.slot),
            c.files.len(),
            c.size,
            risk::describe(spectra_theming_core::cursor::TARGET)
        );
    }
    for c in &m.copies {
        println!("  {:<10} copy {}", c.target, c.path.display());
        if c.target == "obsidian"
            && let Some(missing) = crate::obsidian::missing(&c.path)
        {
            println!("  {:<10}   {missing}", "");
        }
    }
}

/// `electron <app.asar> <out.asar> <target> [--also <script.js>]…`: the
/// archive with the Electron loader (`crate::electron`); `--also` scripts run
/// after it (the tests' probe). Writes only the new `<out.asar>`.
pub fn electron(args: &[String]) -> anyhow::Result<()> {
    let mut plain = Vec::new();
    let mut also = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--also" {
            let p = PathBuf::from(it.next().context("--also needs a file")?);
            let name = p
                .file_name()
                .context("--also needs a file")?
                .to_string_lossy()
                .into_owned();
            let text =
                std::fs::read_to_string(&p).with_context(|| format!("reading {}", p.display()))?;
            also.push((name, text));
        } else {
            plain.push(a.as_str());
        }
    }
    let [input, output, target] = plain[..] else {
        bail!("electron needs <app.asar> <out.asar> <target>");
    };
    let asar = std::fs::read(input).with_context(|| format!("reading {input}"))?;
    let new = crate::electron::with_loader(&asar, target, &also).map_err(anyhow::Error::msg)?;
    crate::out::write_new(output.as_ref(), &new).with_context(|| format!("writing {output}"))
}

/// `after-switch <key>=<value>…`: the dconf keys a Home Manager switch just
/// wrote (GVariant text, Stylix's `color-scheme`); theming's values go back
/// over them, your prior is kept (`Engine::after_switch`). Never fails, so
/// a switch never stops on it; nothing happens while theming is off or
/// neither the dconf nor the cursor target is on.
pub fn after_switch(args: &[String], env: Env, engine: &Engine) {
    let switched: Vec<(String, String)> = args
        .iter()
        .filter_map(|a| a.split_once('='))
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    if engine.out.is_off() {
        return;
    }
    let cfg = match config::load_in(env, &config::source(env)) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("theming: {e:#}");
            return;
        }
    };
    let Some(theme) = crate::serve::theme_path(&cfg, env).and_then(|p| read_theme(&p)) else {
        return;
    };
    let want = crate::serve::dconf_want(&cfg, &theme.mode, engine);
    if !want.is_empty() {
        engine.after_switch(&want, &switched);
    }
}

/// `render --theme <file> --out <dir> [--icons primary|tonal] [--cursor-source <dir>
/// --cursor-size <px>] <target>…`: the built-in targets rendered with that theme,
/// one file each under `<dir>` (`icons`: every installed app's icon; `palette`,
/// `kvantum`: both files; `cursor`: slot a of the cursor theme), as the home-manager module builds the fallbacks
/// from your Stylix colours. Writes only to `<dir>`.
pub fn render(args: &[String]) -> anyhow::Result<()> {
    let mut theme = None;
    let mut dir = None;
    let mut style = icons::Style::default();
    let mut cursor_source = None;
    let mut cursor_size = spectra_theming_core::cursor::DEFAULT_SIZE;
    let mut names = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--theme" => theme = it.next().map(PathBuf::from),
            "--out" => dir = it.next().map(PathBuf::from),
            "--icons" => {
                let s = it.next().map(String::as_str).unwrap_or_default();
                style = serde_json::from_value(s.into())
                    .with_context(|| format!("--icons {s:?}: primary or tonal"))?;
            }
            "--cursor-source" => cursor_source = it.next().map(PathBuf::from),
            "--cursor-size" => {
                let s = it.next().map(String::as_str).unwrap_or_default();
                cursor_size = s.parse().with_context(|| format!("--cursor-size {s:?}"))?;
            }
            n => names.push(n.to_string()),
        }
    }
    let (Some(theme), Some(dir)) = (theme, dir) else {
        bail!("render needs --theme and --out");
    };
    let t = read_theme(&theme).with_context(|| format!("reading {}", theme.display()))?;
    let out = Out::new(dir);
    for n in names {
        if n == spectra_theming_core::cursor::TARGET {
            let src = cursor_source
                .as_ref()
                .context("cursor needs --cursor-source")?;
            let b =
                crate::cursor::build_from(src, &t, "a", cursor_size).map_err(anyhow::Error::msg)?;
            for (f, data) in &b.files {
                out.write_bytes(f, data)?;
            }
            for (f, to) in &b.links {
                out.link_to(f, to)?;
            }
            continue;
        }
        let all = match n.as_str() {
            icons::TARGET => {
                let installed = icons::data_dirs(&spectra_theming_core::paths::env);
                icons::targets(style, &icons::discover(&installed))
            }
            palette::TARGET => palette::targets(),
            kvantum::TARGET => kvantum::targets(),
            _ => vec![targets::builtin(&n).with_context(|| format!("no built-in target {n:?}"))?],
        };
        for b in all {
            let text = render_one(&b.template, &t).with_context(|| b.name.clone())?;
            out.write(&b.file, &text)?;
        }
    }
    Ok(())
}
