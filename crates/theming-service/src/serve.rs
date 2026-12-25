//! `spectra-theming serve`: follows theme.json and the config by polling
//! (a few stats every 50 ms); a change counts once it held for a tick. The
//! wallpaper picker's preview goes out once the selection rests
//! (`preview::Plan`).

use std::path::{Path, PathBuf};
use std::time::Duration;

use spectra_servicekit::watch::Watch;
use spectra_theme_file::ThemeFile;
use spectra_theming_core::Config;
use spectra_theming_core::config::{self, Source};
use spectra_theming_core::manifest::Mirror;
use spectra_theming_core::paths::{self, Env};
use spectra_theming_core::targets::{self, Target};
use spectra_theming_core::vaults::{self, Vaults};
use spectra_theming_core::{cursor, dconf, kvantum};

use crate::engine::Engine;
use crate::engine::cursor::Want as CursorWant;
use crate::out::Out;
use crate::preview::{Pass, Plan};
use crate::reload::Runner;

const TICK: Duration = Duration::from_millis(50);
/// Ticks between looks at the manifest (the portal, Hyprland's events).
const MANIFEST_EVERY: u32 = 5;

/// The theme.json to follow.
pub fn theme_path(cfg: &Config, env: Env) -> Option<PathBuf> {
    cfg.theme
        .clone()
        .or_else(|| spectra_theming_core::paths::theme_json(env))
}

pub fn read_theme(path: &Path) -> Option<ThemeFile> {
    let text = std::fs::read_to_string(path).ok()?;
    match ThemeFile::parse(&text) {
        Ok(t) => Some(t),
        Err(e) => {
            eprintln!("theming: {e}");
            None
        }
    }
}

/// The fallback of a target by name, for targets the config names.
pub fn fallback_of(cfg: &Config) -> impl Fn(&str) -> Option<PathBuf> + '_ {
    move |name| {
        let t = cfg.targets().ok()?;
        t.into_iter().find(|t| t.name == name)?.fallback
    }
}

/// One pass: what the service does on a change.
pub fn step(cfg: &Config, env: Env, engine: &Engine) {
    step_pass(cfg, env, engine, Pass::All);
}

/// A pass over the targets `pass` takes (the picker's preview comes in two).
pub fn step_pass(cfg: &Config, env: Env, engine: &Engine, pass: Pass) {
    if engine.out.is_off() {
        return;
    }
    if !cfg.enable {
        engine.copies(&[]);
        engine.cursor_release();
        engine.settings(&[], &[]);
        engine.cursor_remove();
        engine.apply(&ThemeFile::default(), &[], &fallback_of(cfg));
        return;
    }
    let targets = match cfg.targets() {
        Ok(t) => t,
        Err(e) => {
            eprintln!("theming: {e}");
            return;
        }
    };
    let copies = copies(cfg, env, &targets, engine.out);
    // Unwanted copies go before their file, new ones once it is written.
    engine.copies(&copies);
    if let Some(theme) = theme_path(cfg, env).and_then(|p| read_theme(&p)) {
        let t0 = std::time::Instant::now();
        engine.apply_only(&theme, &targets, &|n| pass.takes(n), &fallback_of(cfg));
        let cur = CursorWant::of(cfg, env);
        // Turned off: Hyprland, then dconf get yours back, then the files go.
        let dropped = cur.is_none() && engine.out.manifest().cursor.is_some();
        match &cur {
            // Never during the picker's preview: only a settled pick.
            Some(w) if pass.takes(cursor::TARGET) && !theme.preview => engine.cursor(w, &theme),
            Some(_) => {}
            None if dropped => engine.cursor_release(),
            None => {}
        }
        let cursor_now = cur.is_some() && pass.takes(cursor::TARGET) && !theme.preview;
        if pass.takes(dconf::TARGET) || dropped || cursor_now {
            engine.settings(&dconf_want(cfg, &theme.mode, engine), &cfg.dconf.command());
        }
        if dropped {
            engine.cursor_remove();
        }
        if std::env::var_os("SPECTRA_THEMING_DEBUG").is_some() {
            let what = if theme.preview { "preview" } else { "pick" };
            let ms = t0.elapsed().as_millis();
            eprintln!("theming: {what} pass {pass:?} in {ms} ms");
        }
    }
    engine.copies(&copies);
}

/// The dconf keys theming holds now: the dconf target's and the cursor's.
pub fn dconf_want(cfg: &Config, mode: &str, engine: &Engine) -> Vec<(String, String)> {
    let mut want = cfg.dconf_want(mode).unwrap_or_default();
    if cfg.cursor_on() {
        want.extend(engine.cursor_setting());
    }
    want
}

/// The vaults that get the snippet: the ones you added, then your config's.
pub fn vaults(cfg: &Config, env: Env, out: &Out) -> Vec<PathBuf> {
    let mut list = out
        .read(vaults::FILE)
        .and_then(|s| Vaults::parse(&s))
        .unwrap_or_default();
    for v in &cfg.obsidian.vaults {
        if let Some(p) = paths::in_home(env, v) {
            list.add(p);
        }
    }
    list.vaults
}

/// Where the running targets' files are copied: the snippet into each vault
/// (obsidian), the theme into Vencord's themes folder (vesktop), into
/// Prism Launcher's (prism) and into Kvantum's config folder (kvantum).
pub fn copies(cfg: &Config, env: Env, targets: &[Target], out: &Out) -> Vec<Mirror> {
    let mirror = |t: &Target, path: PathBuf, keep_dir: bool| Mirror {
        pointer: false,
        target: t.name.clone(),
        path,
        file: t.file.clone(),
        hash: String::new(),
        made_dir: false,
        keep_dir,
    };
    let mut want = Vec::new();
    for t in targets {
        match t.name.as_str() {
            "obsidian" => want.extend(
                vaults(cfg, env, out)
                    .iter()
                    .map(|v| mirror(t, vaults::snippet(v), false)),
            ),
            "vesktop" => {
                let dir = match &cfg.vesktop.themes {
                    Some(d) => paths::in_home(env, d),
                    None => paths::vesktop_themes(env),
                };
                let name = Path::new(&t.file).file_name().map(PathBuf::from);
                if let (Some(dir), Some(name)) = (dir, name) {
                    // Vencord watches this folder while it runs: never removed.
                    want.push(mirror(t, dir.join(name), true));
                }
            }
            "prism" => {
                let dir = match &cfg.prism.themes {
                    Some(d) => paths::in_home(env, d),
                    None => paths::prism_themes(env),
                };
                if let Some(dir) = dir {
                    // Prism makes its own resources folder in there; it goes
                    // with ours when empty.
                    let at = dir.join(targets::PRISM_THEME).join("theme.json");
                    want.push(Mirror {
                        pointer: true,
                        ..mirror(t, at, false)
                    });
                }
            }
            n if kvantum::is_part(n) => {
                let dir = match &cfg.kvantum.dir {
                    Some(d) => paths::in_home(env, d),
                    None => paths::kvantum_dir(env),
                };
                let name = Path::new(&t.file).file_name().map(PathBuf::from);
                if let (Some(dir), Some(name)) = (dir, name) {
                    // A pointer: your kvantum.kvconfig names the theme.
                    want.push(Mirror {
                        pointer: true,
                        ..mirror(t, dir.join(kvantum::THEME).join(name), false)
                    });
                }
            }
            _ => {}
        }
    }
    want
}

pub fn serve(env: Env, out: &Out, run: &dyn Runner) -> anyhow::Result<()> {
    let engine = Engine { out, run };
    let mut src = config::source(env);
    let mut cfg = config::load_in(env, &src).unwrap_or_else(|e| {
        eprintln!("theming: {e:#}; using the defaults");
        Config::default()
    });
    let marker = out.root().join(crate::out::OFF);
    let watched = |c: &Config| {
        let theme = theme_path(c, env)
            .map(Source::App)
            .unwrap_or(Source::Default);
        Watch::new(theme, Some(marker.clone()))
    };
    let mut cfg_watch = Watch::new(src.clone(), None);
    let mut theme_watch = watched(&cfg);
    // The gtk target's portal: started once gtk.css is theming's, at once
    // when the last run left it so: a call during the first pass (likely
    // xdg-desktop-portal after its dconf write) would otherwise have D-Bus
    // start `spectra-theming portal` just to hand the name over.
    let mut portal = out.manifest().entry("gtk").is_some();
    if portal {
        crate::portal::spawn(out.root().to_path_buf());
    }
    let cursor_before = out.manifest().cursor.map(|c| c.key);
    step(&cfg, env, &engine);
    // Hyprland may have started with another cursor: the slot in use again,
    // unless the first pass just switched to a new one.
    if cfg.cursor_on() && !out.is_off() && out.manifest().cursor.map(|c| c.key) == cursor_before {
        engine.cursor_reapply();
    }
    let mut warned = std::collections::BTreeSet::new();
    crate::obsidian::warn_off(out, &mut warned);
    // Hyprland's config reloads: started once hyprland.lua is theming's.
    let mut hyprland = None;
    let mut plan = Plan::default();
    let mut ticks: u32 = 0;
    loop {
        ticks = ticks.wrapping_add(1);
        if ticks % MANIFEST_EVERY == 1 {
            let m = out.manifest();
            if !portal && m.entry("gtk").is_some() {
                crate::portal::spawn(out.root().to_path_buf());
                portal = true;
            }
            if hyprland.is_none()
                && m.entry("hyprland").is_some()
                && let Some(s) = crate::hyprland::socket(env)
            {
                hyprland = Some(crate::hyprland::watch(s));
            }
        }
        if hyprland
            .as_ref()
            .is_some_and(|f| f.swap(false, std::sync::atomic::Ordering::SeqCst))
        {
            engine.reapply("hyprland");
        }
        std::thread::sleep(TICK);
        let now = config::source(env);
        if let Some(s) = cfg_watch.tick(now) {
            src = s;
            match config::load_in(env, &src) {
                Ok(c) => {
                    cfg = c;
                    theme_watch = watched(&cfg);
                    plan = Plan::default();
                    step(&cfg, env, &engine);
                    crate::obsidian::warn_off(out, &mut warned);
                }
                Err(e) => eprintln!("theming: {e:#}; keeping the last config"),
            }
        }
        let theme = theme_path(&cfg, env)
            .map(Source::App)
            .unwrap_or(Source::Default);
        if let Some(src) = theme_watch.tick(theme) {
            let preview = src.path().and_then(read_theme).is_some_and(|t| t.preview);
            let at = std::time::Instant::now();
            plan.changed(at, preview, cfg.preview, cfg.preview_delay());
        }
        if let Some(pass) = plan.due(std::time::Instant::now()) {
            step_pass(&cfg, env, &engine, pass);
            crate::obsidian::warn_off(out, &mut warned);
        }
    }
}
