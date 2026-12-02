//! A revert test per built-in target (116 rule 6): render, then `off`
//! (every app back on its fallback) and `revert` (nothing left).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use spectra_theme_file::ThemeFile;
use spectra_theming_core::render::render;
use spectra_theming_core::targets::{BUILTIN, Kind, Restore, Signal, Target, builtin};

use super::Engine;
use crate::out::Out;
use crate::reload::Runner;

/// Records every reload with the target files as they were at that moment.
pub struct Fake {
    pub root: PathBuf,
    pub log: Mutex<Vec<(String, BTreeMap<String, String>)>>,
    /// A stand-in dconf database for `dconf read|write|reset`.
    pub dconf: Mutex<BTreeMap<String, String>>,
}

fn files(root: &Path) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if let Ok(t) = std::fs::read_to_string(&p) {
                let rel = p.strip_prefix(root).unwrap().to_string_lossy().to_string();
                m.insert(rel, t);
            }
        }
    }
    m
}

impl Fake {
    pub fn new(root: &Path) -> Fake {
        Fake {
            root: root.to_path_buf(),
            log: Mutex::new(Vec::new()),
            dconf: Mutex::new(BTreeMap::new()),
        }
    }
    fn record(&self, what: String) {
        self.log.lock().unwrap().push((what, files(&self.root)));
    }
    pub fn calls(&self) -> Vec<String> {
        self.log
            .lock()
            .unwrap()
            .iter()
            .map(|(w, _)| w.clone())
            .collect()
    }
}

impl Runner for Fake {
    fn signal(&self, comm: &[String], signal: Signal) -> usize {
        self.record(format!("signal {} {signal:?}", comm[0]));
        1
    }
    fn command(&self, argv: &[String]) -> Result<(), String> {
        self.record(format!("command {}", argv.join(" ")));
        let mut db = self.dconf.lock().unwrap();
        match argv.iter().map(String::as_str).collect::<Vec<_>>()[..] {
            ["dconf", "write", k, v] => {
                db.insert(k.into(), v.into());
            }
            ["dconf", "reset", k] => {
                db.remove(k);
            }
            _ => {}
        }
        Ok(())
    }
    /// A stand-in compiler: the LESS's `@blue` line as a CSS rule; `dconf
    /// read` from the stand-in database.
    fn filter(&self, argv: &[String], input: &str) -> Result<String, String> {
        self.record(format!("filter {}", argv.join(" ")));
        if let ["dconf", "read", k] = argv.iter().map(String::as_str).collect::<Vec<_>>()[..] {
            let db = self.dconf.lock().unwrap();
            return Ok(db.get(k).map(|v| format!("{v}\n")).unwrap_or_default());
        }
        let blue = input
            .split("@blue: ")
            .nth(1)
            .and_then(|s| s.split(';').next())
            .ok_or("no @blue")?;
        Ok(format!(
            "@-moz-document domain(\"x.test\") {{ a {{ color: {blue}; }} }}"
        ))
    }
}

pub fn spectra_theme(primary: &str) -> ThemeFile {
    let mut colours: BTreeMap<String, String> = serde_json::from_str(include_str!(
        "../../../../schemes/catppuccin-macchiato.json"
    ))
    .unwrap();
    colours.insert("primary".into(), primary.into());
    let mut t = ThemeFile {
        version: 1,
        scheme: "wallpaper".into(),
        colours,
        ..Default::default()
    };
    t.base16 = spectra_theme_file::base16::from_roles(&t.colours).unwrap();
    t
}

/// Stylix's colours as theming sees them: base16 only.
fn stylix() -> ThemeFile {
    spectra_theme("#8aadf4")
}

struct Setup {
    _d: tempfile::TempDir,
    out: Out,
    fake: Fake,
    fallback: PathBuf,
}

fn setup() -> Setup {
    let d = tempfile::tempdir().unwrap();
    let root = d.path().join("state/spectra/theming");
    let fallback = d.path().join("fallback");
    // The fallbacks, as the home-manager module renders them.
    let fb = Out::new(fallback.clone());
    for n in BUILTIN {
        let b = builtin(n).unwrap();
        fb.write(&b.file, &render(&b.template, &stylix()).unwrap())
            .unwrap();
    }
    Setup {
        fake: Fake::new(&root),
        out: Out::new(root),
        fallback,
        _d: d,
    }
}

fn with_fallback(name: &str, s: &Setup) -> Target {
    let mut t = builtin(name).unwrap();
    t.fallback = Some(s.fallback.join(&t.file));
    t
}

#[test]
fn each_target_renders_reverts_to_its_fallback_and_leaves_nothing() {
    for name in BUILTIN {
        let s = setup();
        let e = Engine {
            out: &s.out,
            run: &s.fake,
        };
        let t = with_fallback(name, &s);
        let fb = std::fs::read_to_string(t.fallback.as_ref().unwrap()).unwrap();
        let fallback_of = |n: &str| (n == name).then(|| t.fallback.clone().unwrap());
        // Red as the primary, a surface and lavender: every template uses one.
        let mut red = spectra_theme("#ff0000");
        for k in ["base01", "base07"] {
            red.base16.insert(k.into(), "#ff0000".into());
        }

        e.apply(&red, std::slice::from_ref(&t), &fallback_of);
        let live = s.out.read(&t.file).unwrap();
        // teams carries only the mode (Teams' own theme does the colours).
        let want = if name == "teams" {
            "spectra-mode: dark"
        } else {
            "ff0000"
        };
        assert!(live.contains(want), "{name}: rendered the live theme");
        let reloads = s.fake.calls().len();
        assert_eq!(
            reloads,
            usize::from(t.reload != spectra_theming_core::targets::Reload::None),
            "{name}"
        );

        // Unchanged theme: no write, no reload.
        e.apply(&red, std::slice::from_ref(&t), &fallback_of);
        assert_eq!(s.fake.calls().len(), reloads, "{name}: idle");

        e.off(&fallback_of, &[]);
        let log = s.fake.log.lock().unwrap().clone();
        match (t.kind, t.restore) {
            (Kind::Pointer, _) => {
                assert_eq!(
                    s.out.read(&t.file).as_deref(),
                    Some(fb.as_str()),
                    "{name}: keeps the fallback"
                );
            }
            (Kind::Include, Restore::Apply) => {
                let (_, at_reload) = log.last().unwrap();
                assert_eq!(
                    at_reload.get(&t.file),
                    Some(&fb),
                    "{name}: the app was handed the fallback"
                );
                assert!(s.out.read(&t.file).is_none(), "{name}: then deleted");
            }
            (Kind::Include, Restore::Reread) => {
                assert!(s.out.read(&t.file).is_none(), "{name}: deleted");
                if t.reload != spectra_theming_core::targets::Reload::None {
                    let (_, at_reload) = log.last().unwrap();
                    assert!(
                        !at_reload.contains_key(&t.file),
                        "{name}: reloaded after the delete"
                    );
                }
            }
        }
        assert!(s.out.is_off());
        // Paused: a new theme changes nothing.
        let before = s.fake.calls().len();
        crate::serve::step(&spectra_theming_core::Config::default(), &|_| None, &e);
        assert_eq!(s.fake.calls().len(), before, "{name}: off holds");

        e.revert();
        assert!(!s.out.root().exists(), "{name}: nothing left");
    }
}

#[test]
fn a_dropped_target_gets_its_fallback_back() {
    let s = setup();
    let e = Engine {
        out: &s.out,
        run: &s.fake,
    };
    let kitty = with_fallback("kitty", &s);
    let tmux = with_fallback("tmux", &s);
    let fo = |n: &str| Some(s.fallback.join(builtin(n).unwrap().file));
    e.apply(
        &spectra_theme("#00ff00"),
        &[kitty.clone(), tmux.clone()],
        &fo,
    );
    assert!(s.out.read("tmux.conf").is_some());
    e.apply(&spectra_theme("#00ff00"), &[kitty], &fo);
    assert!(s.out.read("tmux.conf").is_none(), "tmux left the config");
    assert!(s.out.manifest().entry("tmux").is_none());
    assert!(s.out.manifest().entry("kitty").is_some());
}

#[test]
fn revert_without_config_uses_the_revert_reload() {
    let s = setup();
    let e = Engine {
        out: &s.out,
        run: &s.fake,
    };
    e.apply(
        &spectra_theme("#0000ff"),
        &[builtin("hyprland").unwrap()],
        &|_| None,
    );
    e.revert();
    assert_eq!(
        s.fake.calls().last().unwrap(),
        "command hyprctl reload config-only"
    );
    assert!(!s.out.root().exists());
}

#[test]
fn revert_keeps_what_theming_did_not_write() {
    let s = setup();
    let e = Engine {
        out: &s.out,
        run: &s.fake,
    };
    e.apply(
        &spectra_theme("#0000ff"),
        &[builtin("kitty").unwrap()],
        &|_| None,
    );
    std::fs::write(s.out.root().join("yours.txt"), "x").unwrap();
    e.revert();
    assert_eq!(
        std::fs::read_to_string(s.out.root().join("yours.txt")).unwrap(),
        "x"
    );
    assert!(s.out.read("kitty.conf").is_none());
}

/// Hyprland forgets `hyprctl eval` at a config reload: the eval runs again
/// while the target is live, never while off.
#[test]
fn reapply_evaluates_hyprland_again_only_while_live() {
    let s = setup();
    let e = Engine {
        out: &s.out,
        run: &s.fake,
    };
    let h = with_fallback("hyprland", &s);
    let fo = |_: &str| h.fallback.clone();
    e.reapply("hyprland");
    assert!(s.fake.calls().is_empty(), "nothing rendered yet");
    e.apply(&spectra_theme("#0000ff"), std::slice::from_ref(&h), &fo);
    let n = s.fake.calls().len();
    e.reapply("hyprland");
    assert_eq!(s.fake.calls().len(), n + 1);
    assert!(
        s.fake
            .calls()
            .last()
            .unwrap()
            .starts_with("command hyprctl eval dofile(")
    );
    e.off(&fo, &[]);
    let n = s.fake.calls().len();
    e.reapply("hyprland");
    assert_eq!(s.fake.calls().len(), n, "off: nothing");
}
