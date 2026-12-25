use std::path::PathBuf;

use anyhow::{Context, bail};
use spectra_theming::engine::Engine;
use spectra_theming::out::Out;
use spectra_theming::reload::System;
use spectra_theming::{cli, serve};
use spectra_theming_core::config;
use spectra_theming_core::paths::{self, env};

const USAGE: &str = "\
spectra-theming: other apps follow Spectra's colours

  serve                         follow theme.json and the config
  portal                        the gtk target's settings portal alone, from
                                what serve left (D-Bus starts it)
  status                        what theming wrote (the manifest)
  off                           every app back on its fallback; pause
  on                            follow the theme again
  revert                        remove everything theming wrote
  after-switch <key>=<value>... the dconf keys a Home Manager switch just
                                wrote: theming's values back over them (the
                                dconf and cursor targets; your prior kept)
  obsidian list                 Obsidian's vaults; which get the snippet
  obsidian add|remove <vault>   link the snippet into a vault, or take it out
  render --theme <theme.json> --out <dir> [--cursor-source <dir>] <target>...
                                render built-in targets into <dir> (fallbacks;
                                cursor: the cursor theme from a source theme)
  electron <app.asar> <out.asar> <target> [--also <script.js>]...
                                an Electron app's archive with the loader that
                                follows <target>.css live (build time)";

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first() else {
        println!("{USAGE}");
        return Ok(());
    };
    if cmd == "render" {
        return cli::render(&args[1..]);
    }
    if cmd == "electron" {
        return cli::electron(&args[1..]);
    }
    let root: PathBuf = paths::out_dir(&env).context("no HOME or XDG_STATE_HOME")?;
    let out = Out::new(root);
    let engine = Engine {
        out: &out,
        run: &System,
    };
    let cfg = || config::load_in(&env, &config::source(&env));
    match cmd.as_str() {
        "serve" => serve::serve(&env, &out, &System),
        "portal" => Ok(spectra_theming::portal::standalone(
            out.root().to_path_buf(),
        )?),
        "status" => {
            cli::status(&out);
            Ok(())
        }
        "off" => {
            let c = cfg().unwrap_or_default();
            let targets = c.targets().unwrap_or_default();
            engine.off(
                &serve::fallback_of(&c),
                &serve::copies(&c, &env, &targets, &out),
            );
            println!("theming is off: every app is back on its own colours");
            Ok(())
        }
        "on" => {
            out.set_off(false)?;
            let c = cfg()?;
            serve::step(&c, &env, &engine);
            Ok(())
        }
        "obsidian" => {
            let c = cfg().unwrap_or_default();
            spectra_theming::obsidian::run(&args[1..], &env, &c, &engine)
        }
        "revert" => {
            engine.revert();
            Ok(())
        }
        "after-switch" => {
            cli::after_switch(&args[1..], &env, &engine);
            Ok(())
        }
        "-h" | "--help" | "help" => {
            println!("{USAGE}");
            Ok(())
        }
        other => bail!("unknown command {other:?}\n\n{USAGE}"),
    }
}
