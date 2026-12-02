//! The kvantum target's revert (133): copied into Kvantum's config folder
//! under serve, the fallback in the copies at `off` (a pointer), and the
//! home as before after a revert, the theme's folder too.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::Path;

use crate::engine::Engine;
use crate::engine::tests::{Fake, spectra_theme};
use crate::out::Out;
use crate::tests::snapshot;

fn write(p: &Path, text: &str) {
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, text).unwrap();
}

#[test]
fn kvantum_theme_follows_serve_off_and_revert() {
    let d = tempfile::tempdir().unwrap();
    let home = d.path().to_path_buf();
    let state = home.join(".local/state");
    let config = home.join(".config");
    // Home Manager's kvantum.kvconfig naming the theme, Stylix's theme beside it.
    write(
        &config.join("Kvantum/kvantum.kvconfig"),
        "[General]\ntheme=Spectra\n",
    );
    write(
        &config.join("Kvantum/Base16Kvantum/Base16Kvantum.kvconfig"),
        "[%General]\n",
    );
    write(
        &home.join("fallback/kvantum/Spectra.kvconfig"),
        "[%General]\n; stylix\n",
    );
    write(&home.join("fallback/kvantum/Spectra.svg"), "<svg/>\n");
    write(
        &state.join("spectra/theme.json"),
        &spectra_theme("#ff8800").to_json(),
    );
    write(
        &config.join("spectra/theming.toml"),
        &format!(
            "fallback = {:?}\n[targets.kvantum]\n",
            home.join("fallback")
        ),
    );
    let before = snapshot(&home);

    let vars: BTreeMap<&str, OsString> = [
        ("HOME", home.clone().into_os_string()),
        ("XDG_STATE_HOME", state.clone().into_os_string()),
        ("XDG_CONFIG_HOME", config.clone().into_os_string()),
    ]
    .into();
    let env = move |k: &str| vars.get(k).cloned();
    let out = Out::new(spectra_theming_core::paths::out_dir(&env).unwrap());
    let fake = Fake::new(out.root());
    let engine = Engine {
        out: &out,
        run: &fake,
    };
    let cfg =
        spectra_theming_core::config::load(&spectra_theming_core::config::source(&env)).unwrap();

    crate::serve::step(&cfg, &env, &engine);
    let theme = config.join("Kvantum/Spectra");
    let kv = std::fs::read_to_string(theme.join("Spectra.kvconfig")).unwrap();
    let svg = std::fs::read_to_string(theme.join("Spectra.svg")).unwrap();
    assert!(
        kv.contains("\nhighlight.color=#ff8800\n"),
        "the live accent"
    );
    assert!(svg.contains("#ff8800") && svg.contains("</svg>"));
    assert!(!theme.join("Spectra.svg").is_symlink(), "real files");
    assert_eq!(
        kv,
        std::fs::read_to_string(out.root().join("kvantum/Spectra.kvconfig")).unwrap()
    );
    assert!(
        fake.calls().is_empty(),
        "nothing to reload: apps read it at start"
    );
    let during = snapshot(&home);
    for k in during.keys().filter(|k| before.get(*k) != during.get(*k)) {
        assert!(
            k.starts_with(".local/state/spectra/theming")
                || k.starts_with(".config/Kvantum/Spectra"),
            "wrote outside: {k}"
        );
    }

    // A theme change rewrites the copies.
    write(
        &state.join("spectra/theme.json"),
        &spectra_theme("#00ff88").to_json(),
    );
    crate::serve::step(&cfg, &env, &engine);
    let kv = std::fs::read_to_string(theme.join("Spectra.kvconfig")).unwrap();
    assert!(kv.contains("\nhighlight.color=#00ff88\n"));

    let targets = cfg.targets().unwrap();
    engine.off(
        &crate::serve::fallback_of(&cfg),
        &crate::serve::copies(&cfg, &env, &targets, &out),
    );
    assert_eq!(
        std::fs::read_to_string(theme.join("Spectra.kvconfig")).unwrap(),
        "[%General]\n; stylix\n",
        "off: the copies keep your fallback (kvantum.kvconfig still names Spectra)"
    );
    assert_eq!(
        std::fs::read_to_string(theme.join("Spectra.svg")).unwrap(),
        "<svg/>\n"
    );

    engine.revert();
    // Spectra's file as at the start; the rest is theming's to clean up.
    write(
        &state.join("spectra/theme.json"),
        &spectra_theme("#ff8800").to_json(),
    );
    assert_eq!(snapshot(&home), before, "nothing left, the folder too");
}

#[test]
fn no_kvantum_folder_no_copy() {
    let d = tempfile::tempdir().unwrap();
    let home = d.path().to_path_buf();
    let state = home.join(".local/state");
    let config = home.join(".config");
    write(
        &state.join("spectra/theme.json"),
        &spectra_theme("#ff8800").to_json(),
    );
    write(&config.join("spectra/theming.toml"), "[targets.kvantum]\n");
    let vars: BTreeMap<&str, OsString> = [
        ("HOME", home.clone().into_os_string()),
        ("XDG_STATE_HOME", state.clone().into_os_string()),
        ("XDG_CONFIG_HOME", config.clone().into_os_string()),
    ]
    .into();
    let env = move |k: &str| vars.get(k).cloned();
    let out = Out::new(spectra_theming_core::paths::out_dir(&env).unwrap());
    let fake = Fake::new(out.root());
    let engine = Engine {
        out: &out,
        run: &fake,
    };
    let cfg =
        spectra_theming_core::config::load(&spectra_theming_core::config::source(&env)).unwrap();
    crate::serve::step(&cfg, &env, &engine);
    assert!(out.root().join("kvantum/Spectra.svg").exists());
    assert!(
        !config.join("Kvantum").exists(),
        "Kvantum not set up: left alone"
    );
}

/// A theme written by you at that place is never touched.
#[test]
fn your_own_spectra_theme_stays() {
    let d = tempfile::tempdir().unwrap();
    let home = d.path().to_path_buf();
    let state = home.join(".local/state");
    let config = home.join(".config");
    write(&config.join("Kvantum/Spectra/Spectra.kvconfig"), "mine\n");
    write(
        &state.join("spectra/theme.json"),
        &spectra_theme("#ff8800").to_json(),
    );
    write(&config.join("spectra/theming.toml"), "[targets.kvantum]\n");
    let vars: BTreeMap<&str, OsString> = [
        ("HOME", home.clone().into_os_string()),
        ("XDG_STATE_HOME", state.clone().into_os_string()),
        ("XDG_CONFIG_HOME", config.clone().into_os_string()),
    ]
    .into();
    let env = move |k: &str| vars.get(k).cloned();
    let out = Out::new(spectra_theming_core::paths::out_dir(&env).unwrap());
    let fake = Fake::new(out.root());
    let engine = Engine {
        out: &out,
        run: &fake,
    };
    let cfg =
        spectra_theming_core::config::load(&spectra_theming_core::config::source(&env)).unwrap();
    crate::serve::step(&cfg, &env, &engine);
    engine.revert();
    assert_eq!(
        std::fs::read_to_string(config.join("Kvantum/Spectra/Spectra.kvconfig")).unwrap(),
        "mine\n"
    );
    assert!(
        !config.join("Kvantum/Spectra/Spectra.svg").exists(),
        "the svg went with the revert"
    );
}
