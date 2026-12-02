//! `spectra-theming obsidian list|add|remove`: which vaults get the snippet,
//! chosen here instead of in your Nix. Obsidian's own vault list is read to
//! suggest; adding one stays your action. Also what is still missing per
//! vault: the one switch theming can't make (Obsidian's own setting).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use anyhow::{Context, bail};
use spectra_theming_core::Config;
use spectra_theming_core::paths::{self, Env};
use spectra_theming_core::vaults::{self, Vaults};

use crate::engine::Engine;
use crate::out::Out;
use crate::serve;

const USAGE: &str = "spectra-theming obsidian list | add <vault> | remove <vault>
  <vault>: a vault's folder, or its name as Obsidian lists it";

const SWITCH_ON: &str = "switch the `spectra` snippet on once in Obsidian \
     (Settings → Appearance → CSS snippets)";

fn chosen(out: &Out) -> Vaults {
    out.read(vaults::FILE)
        .and_then(|s| Vaults::parse(&s))
        .unwrap_or_default()
}

fn known(env: Env) -> Vec<PathBuf> {
    vaults::obsidian_json(env)
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map(|s| vaults::registered(&s))
        .unwrap_or_default()
}

fn target_on(cfg: &Config) -> bool {
    cfg.enable && cfg.targets.get("obsidian").is_some_and(|t| t.enable)
}

fn from_config(cfg: &Config, env: Env) -> Vec<PathBuf> {
    cfg.obsidian
        .vaults
        .iter()
        .filter_map(|v| paths::in_home(env, v))
        .collect()
}

pub fn run(args: &[String], env: Env, cfg: &Config, engine: &Engine) -> anyhow::Result<()> {
    let out = engine.out;
    let known = known(env);
    let cwd = std::env::current_dir().context("no current directory")?;
    let (cmd, arg) = (args.first().map(String::as_str), args.get(1));
    let mut list = chosen(out);
    match (cmd, arg) {
        (None | Some("list"), None) => {
            print_list(&list, &from_config(cfg, env), &known);
            if !target_on(cfg) {
                println!("(the obsidian target is not on: no vault gets the snippet)");
            }
            return Ok(());
        }
        (Some("add"), Some(a)) => {
            let v = vaults::resolve(a, &cwd, &known).map_err(anyhow::Error::msg)?;
            if !v.join(".obsidian").is_dir() {
                bail!(
                    "{} is not an Obsidian vault (no .obsidian folder)",
                    v.display()
                );
            }
            if !list.add(v.clone()) {
                println!("{} is on already", v.display());
                report(&v, out, cfg);
                return Ok(());
            }
            out.write(vaults::FILE, &list.to_json())?;
            serve::step(cfg, env, engine);
            report(&v, out, cfg);
        }
        (Some("remove"), Some(a)) => {
            let v = vaults::resolve(a, &cwd, &list.vaults).map_err(anyhow::Error::msg)?;
            if !list.remove(&v) {
                bail!(
                    "{} is not on (see `spectra-theming obsidian list`)",
                    v.display()
                );
            }
            out.write(vaults::FILE, &list.to_json())?;
            serve::step(cfg, env, engine);
            if from_config(cfg, env).contains(&v) {
                println!(
                    "{}: forgotten here, but your config (obsidian.vaults) still names it",
                    v.display()
                );
            } else {
                println!("{}: the snippet is gone", v.display());
            }
        }
        _ => bail!("{USAGE}"),
    }
    Ok(())
}

fn print_list(list: &Vaults, config: &[PathBuf], known: &[PathBuf]) {
    if known.is_empty() && list.vaults.is_empty() && config.is_empty() {
        println!("no vaults: Obsidian lists none, and none was added");
        return;
    }
    let mark = |v: &PathBuf| {
        if config.contains(v) {
            "on (config)"
        } else if list.vaults.contains(v) {
            "on"
        } else {
            ""
        }
    };
    for v in known {
        println!("{:<11} {}", mark(v), v.display());
    }
    let extra: BTreeSet<&PathBuf> = list.vaults.iter().chain(config).collect();
    for v in extra.into_iter().filter(|v| !known.contains(v)) {
        println!("{:<11} {} (not in Obsidian's list)", mark(v), v.display());
    }
}

/// What a vault still needs, for `add` and `status`.
pub fn missing(snippet: &Path) -> Option<&'static str> {
    match vaults::snippet_on(snippet) {
        Some(true) => None,
        Some(false) => Some(SWITCH_ON),
        None => Some("its .obsidian/appearance.json can't be read"),
    }
}

fn report(v: &Path, out: &Out, cfg: &Config) {
    let s = vaults::snippet(v);
    let copied = out.manifest().copies.iter().any(|c| c.path == s);
    if copied {
        match missing(&s) {
            None => println!("{}: the snippet is there and on", v.display()),
            Some(m) => println!("{}: the snippet is there; {m}", v.display()),
        }
    } else if out.is_off() {
        println!("{}: added; written at `spectra-theming on`", v.display());
    } else if !target_on(cfg) {
        println!(
            "{}: added; written once the obsidian target is on \
             (programs.spectra.theming.apps or [targets.obsidian])",
            v.display()
        );
    } else if std::fs::symlink_metadata(&s).is_ok() {
        println!(
            "{}: .obsidian/snippets/spectra.css is a file of yours; left alone \
             (remove it to get theming's)",
            v.display()
        );
    } else {
        println!("{}: added; written after the first render", v.display());
    }
}

/// Logs each vault whose snippet is off, once per run.
pub fn warn_off(out: &Out, warned: &mut BTreeSet<PathBuf>) {
    for c in out.manifest().copies {
        if c.target != "obsidian" || warned.contains(&c.path) {
            continue;
        }
        if let Some(m) = missing(&c.path) {
            let vault = c.path.ancestors().nth(3).unwrap_or(&c.path);
            eprintln!("theming: obsidian {}: {m}", vault.display());
            warned.insert(c.path);
        }
    }
}
