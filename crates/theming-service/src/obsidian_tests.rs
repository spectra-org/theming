//! The copies outside theming's directory (Obsidian vaults, Vencord's
//! themes): made only where you chose, real files that follow each render,
//! never over a file of yours, gone with `off`, back with `on`, nothing left
//! after `revert`; and the links an older version made replaced by them.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use spectra_theming_core::manifest::Link;
use spectra_theming_core::vaults::{self, Vaults};

use crate::engine::Engine;
use crate::engine::tests::{Fake, spectra_theme};
use crate::out::Out;
use crate::serve::step;
use crate::tests::snapshot;

/// Everything but theming's own directory.
fn outside(s: BTreeMap<String, String>) -> BTreeMap<String, String> {
    s.into_iter()
        .filter(|(k, _)| !k.starts_with(".local/state/spectra/theming"))
        .collect()
}

fn home_with(files: &[(&str, &str)], config: &str) -> (tempfile::TempDir, PathBuf) {
    let d = tempfile::tempdir().unwrap();
    let home = d.path().to_path_buf();
    for (f, text) in files {
        let p = home.join(f);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
    for d in [".local/state/spectra", ".config/spectra"] {
        std::fs::create_dir_all(home.join(d)).unwrap();
    }
    set_theme(&home, "#ff8800");
    std::fs::write(
        home.join(".config/spectra/theming.toml"),
        format!("fallback = {:?}\n{config}", home.join("fallback")),
    )
    .unwrap();
    (d, home)
}

fn set_theme(home: &Path, primary: &str) {
    std::fs::write(
        home.join(".local/state/spectra/theme.json"),
        spectra_theme(primary).to_json(),
    )
    .unwrap();
}

fn env_of(home: &Path) -> impl Fn(&str) -> Option<OsString> + use<> {
    let vars: BTreeMap<&str, OsString> = [("HOME", home.to_path_buf().into_os_string())].into();
    move |k: &str| vars.get(k).cloned()
}

#[test]
fn vault_copies_come_and_go_and_leave_nothing() {
    let (_d, home) = home_with(
        &[
            ("Obsidian/main/.obsidian/snippets/mine.css", "body{}\n"),
            ("Obsidian/work/.obsidian/app.json", "{}"),
            (
                "Obsidian/own/.obsidian/snippets/spectra.css",
                "/* mine */\n",
            ),
            ("Obsidian/cfg/.obsidian/app.json", "{}"),
            ("fallback/obsidian/spectra.css", "/* off */\n"),
        ],
        "obsidian.vaults = [\"Obsidian/cfg\"]\n[targets.obsidian]\n",
    );
    let before = snapshot(&home);
    let env = env_of(&home);
    let out = Out::new(spectra_theming_core::paths::out_dir(&env).unwrap());
    let fake = Fake::new(out.root());
    let engine = Engine {
        out: &out,
        run: &fake,
    };
    let cfg =
        spectra_theming_core::config::load(&spectra_theming_core::config::source(&env)).unwrap();
    let mut list = Vaults::default();
    for v in ["main", "work", "own"] {
        list.add(home.join("Obsidian").join(v));
    }
    out.write(vaults::FILE, &list.to_json()).unwrap();

    step(&cfg, &env, &engine);
    let snippet = |v: &str| home.join(format!("Obsidian/{v}/.obsidian/snippets/spectra.css"));
    let text = |v: &str| std::fs::read_to_string(snippet(v)).unwrap();
    for v in ["main", "work", "cfg"] {
        assert!(!snippet(v).is_symlink(), "{v}: a real file");
        assert!(text(v).contains("ff8800"), "{v}: the render");
    }
    assert_eq!(text("own"), "/* mine */\n", "a file of yours stays");
    assert_eq!(out.manifest().copies.len(), 3);
    assert!(
        fake.calls().is_empty(),
        "Obsidian is never asked: it watches"
    );

    // A new theme reaches every vault's file.
    set_theme(&home, "#00ff88");
    step(&cfg, &env, &engine);
    for v in ["main", "work", "cfg"] {
        assert!(text(v).contains("00ff88"), "{v}: follows the theme");
    }

    // A copy you edited is yours from then on.
    std::fs::write(snippet("work"), "/* edited */\n").unwrap();
    set_theme(&home, "#123456");
    step(&cfg, &env, &engine);
    assert_eq!(text("work"), "/* edited */\n");
    assert!(text("main").contains("123456"));
    // Yours now, with its folder: you take both away.
    std::fs::remove_dir_all(snippet("work").parent().unwrap()).unwrap();
    set_theme(&home, "#ff8800");

    engine.off(&crate::serve::fallback_of(&cfg), &[]);
    assert_eq!(
        outside(snapshot(&home)),
        outside(before.clone()),
        "off: the copies are gone"
    );
    out.set_off(false).unwrap();
    step(&cfg, &env, &engine);
    assert!(
        snippet("main").is_file() && snippet("work").is_file(),
        "on: back"
    );

    list.remove(&home.join("Obsidian/main"));
    out.write(vaults::FILE, &list.to_json()).unwrap();
    step(&cfg, &env, &engine);
    assert!(!snippet("main").exists() && snippet("work").exists());
    assert!(
        home.join("Obsidian/main/.obsidian/snippets/mine.css")
            .exists()
    );

    engine.revert();
    assert_eq!(
        snapshot(&home),
        before,
        "nothing left, nothing else touched"
    );
}

/// The link an older version made (and the Home Manager link of an older
/// config) becomes a copy: Obsidian never saw changes through it.
#[test]
fn an_old_link_becomes_a_copy() {
    let (_d, home) = home_with(
        &[("Obsidian/main/.obsidian/app.json", "{}")],
        "[targets.obsidian]\n",
    );
    let env = env_of(&home);
    let out = Out::new(spectra_theming_core::paths::out_dir(&env).unwrap());
    let fake = Fake::new(out.root());
    let engine = Engine {
        out: &out,
        run: &fake,
    };
    let cfg =
        spectra_theming_core::config::load(&spectra_theming_core::config::source(&env)).unwrap();
    let vault = home.join("Obsidian/main");
    let at = vaults::snippet(&vault);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::os::unix::fs::symlink(out.root().join("obsidian/spectra.css"), &at).unwrap();
    let mut m = out.manifest();
    m.links.push(Link {
        target: "obsidian".into(),
        path: at.clone(),
        file: "obsidian/spectra.css".into(),
        made_dir: true,
    });
    out.save_manifest(&m).unwrap();
    let mut list = Vaults::default();
    list.add(vault);
    out.write(vaults::FILE, &list.to_json()).unwrap();

    step(&cfg, &env, &engine);
    assert!(at.is_file() && !at.is_symlink());
    let m = out.manifest();
    assert!(m.links.is_empty());
    assert!(m.copies[0].made_dir, "the folder still goes with it");
    engine.revert();
    assert!(!at.parent().unwrap().exists());
}

#[test]
fn vencords_themes_folder_gets_a_copy_and_keeps_its_folder() {
    let (_d, home) = home_with(
        &[(".config/vesktop/settings.json", "{}")],
        "[targets.vesktop]\n",
    );
    let before = snapshot(&home);
    let env = env_of(&home);
    let out = Out::new(spectra_theming_core::paths::out_dir(&env).unwrap());
    let fake = Fake::new(out.root());
    let engine = Engine {
        out: &out,
        run: &fake,
    };
    let cfg =
        spectra_theming_core::config::load(&spectra_theming_core::config::source(&env)).unwrap();
    step(&cfg, &env, &engine);
    let theme = home.join(".config/vesktop/themes/spectra.theme.css");
    assert!(theme.is_file() && !theme.is_symlink());
    assert!(std::fs::read_to_string(&theme).unwrap().contains("ff8800"));
    set_theme(&home, "#00ff88");
    step(&cfg, &env, &engine);
    assert!(std::fs::read_to_string(&theme).unwrap().contains("00ff88"));

    set_theme(&home, "#ff8800");
    engine.revert();
    let mut after = snapshot(&home);
    assert_eq!(
        after.remove(".config/vesktop/themes").as_deref(),
        Some("<dir>"),
        "Vencord's folder stays: it watches it while it runs"
    );
    assert_eq!(after, before);
}

/// An older config linked Vesktop's whole themes folder to theming's: the
/// file is already there, so nothing is copied into theming's own folder.
#[test]
fn an_old_vesktop_folder_link_is_left_to_home_manager() {
    let (_d, home) = home_with(
        &[(".config/vesktop/settings.json", "{}")],
        "[targets.vesktop]\n",
    );
    let env = env_of(&home);
    let out = Out::new(spectra_theming_core::paths::out_dir(&env).unwrap());
    let fake = Fake::new(out.root());
    let engine = Engine {
        out: &out,
        run: &fake,
    };
    std::fs::create_dir_all(out.root().join("vesktop")).unwrap();
    std::os::unix::fs::symlink(
        out.root().join("vesktop"),
        home.join(".config/vesktop/themes"),
    )
    .unwrap();
    let cfg =
        spectra_theming_core::config::load(&spectra_theming_core::config::source(&env)).unwrap();
    step(&cfg, &env, &engine);
    assert!(out.manifest().copies.is_empty());
    assert_eq!(
        std::fs::read_dir(out.root().join("vesktop"))
            .unwrap()
            .count(),
        1,
        "only the render, no copy of it"
    );
}
