//! The cursor target's revert test (116 rule 6) and its slots; then the
//! same through `serve::step` with the config, the preview and `off`.

use std::collections::BTreeMap;
use std::ffi::OsString;

use spectra_theming_core::dconf::CURSOR_THEME;

use super::Want;
use crate::engine::Engine;
use crate::engine::tests::{Fake, spectra_theme};
use crate::out::Out;

fn want(src: &std::path::Path) -> Want {
    Want {
        source: src.to_path_buf(),
        size: 24,
        fallback: Some("catppuccin-macchiato-dark-cursors".into()),
        hyprctl: vec!["hyprctl".into()],
    }
}

fn hyprctl(f: &Fake) -> Vec<String> {
    f.calls()
        .into_iter()
        .filter(|c| c.starts_with("command hyprctl"))
        .collect()
}

#[test]
fn renders_into_the_free_slot_switches_and_reverts() {
    let d = tempfile::tempdir().unwrap();
    let src = d.path().join("src");
    crate::cursor::tests::source(&src);
    let out = Out::new(d.path().join("theming"));
    let fake = Fake::new(out.root());
    let e = Engine {
        out: &out,
        run: &fake,
    };
    let w = want(&src);
    let root = out.root().to_path_buf();
    let link = root.join("share/icons/spectra-cursor");

    e.cursor(&w, &spectra_theme("#8aadf4"));
    assert_eq!(
        hyprctl(&fake),
        ["command hyprctl setcursor spectra-cursor-a 24"]
    );
    assert_eq!(
        std::fs::read_link(&link).unwrap(),
        std::path::Path::new("spectra-cursor-a")
    );
    assert!(
        root.join("share/icons/spectra-cursor-a/cursors/left_ptr")
            .exists()
    );
    assert_eq!(
        e.cursor_setting(),
        Some((CURSOR_THEME.into(), "'spectra-cursor-a'".into()))
    );

    // The same colours: nothing.
    e.cursor(&w, &spectra_theme("#8aadf4"));
    assert_eq!(hyprctl(&fake).len(), 1);

    // New colours: slot b, while a stays as it was.
    let a_hlc = root.join("share/icons/spectra-cursor-a/hyprcursors/wait.hlc");
    let before = std::fs::read(&a_hlc).unwrap();
    e.cursor(&w, &spectra_theme("#ff8800"));
    assert_eq!(
        hyprctl(&fake)[1],
        "command hyprctl setcursor spectra-cursor-b 24"
    );
    assert_eq!(
        std::fs::read(&a_hlc).unwrap(),
        before,
        "the old slot is not rewritten"
    );
    assert_eq!(
        std::fs::read_link(&link).unwrap(),
        std::path::Path::new("spectra-cursor-b")
    );
    // And back to a, rendered anew.
    e.cursor(&w, &spectra_theme("#00ff00"));
    assert_eq!(
        hyprctl(&fake)[2],
        "command hyprctl setcursor spectra-cursor-a 24"
    );
    assert_ne!(std::fs::read(&a_hlc).unwrap(), before);

    // dconf as serve does it.
    e.settings(&[e.cursor_setting().unwrap()], &["dconf".into()]);
    assert_eq!(out.manifest().settings[0].target, "cursor");

    e.revert();
    let calls = fake.calls();
    let release = calls
        .iter()
        .position(|c| c == "command hyprctl setcursor catppuccin-macchiato-dark-cursors 24")
        .expect("Hyprland gets yours back");
    let reset = calls
        .iter()
        .position(|c| *c == format!("command dconf reset {CURSOR_THEME}"))
        .expect("dconf too");
    assert!(release < reset, "Hyprland first, then dconf");
    // At the switch back the files were still there.
    let at_release = &fake.log.lock().unwrap()[release].1;
    assert!(at_release.contains_key("share/icons/spectra-cursor-a/manifest.hl"));
    assert!(!root.exists(), "nothing left");
    assert!(fake.dconf.lock().unwrap().is_empty());
}

#[test]
fn a_broken_source_changes_nothing() {
    let d = tempfile::tempdir().unwrap();
    let out = Out::new(d.path().join("theming"));
    let fake = Fake::new(out.root());
    let e = Engine {
        out: &out,
        run: &fake,
    };
    e.cursor(&want(&d.path().join("missing")), &spectra_theme("#8aadf4"));
    assert!(hyprctl(&fake).is_empty());
    assert!(out.manifest().cursor.is_none());
    assert_eq!(e.cursor_setting(), None);
}

#[test]
fn serve_follows_picks_not_previews_and_off_puts_yours_back() {
    let d = tempfile::tempdir().unwrap();
    let home = d.path().to_path_buf();
    let state = home.join(".local/state");
    let config = home.join(".config");
    let src = home.join("cursors");
    crate::cursor::tests::source(&src);
    std::fs::create_dir_all(state.join("spectra")).unwrap();
    std::fs::create_dir_all(config.join("spectra")).unwrap();
    let toml = format!(
        "[targets.cursor]\n[cursor]\nsource = \"{}\"\nsize = 32\nfallback = \"mine\"\n",
        src.display()
    );
    std::fs::write(config.join("spectra/theming.toml"), &toml).unwrap();
    let theme = state.join("spectra/theme.json");
    std::fs::write(&theme, spectra_theme("#ff8800").to_json()).unwrap();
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
    let load =
        || spectra_theming_core::config::load(&spectra_theming_core::config::source(&env)).unwrap();
    let cfg = load();
    let db = |f: &Fake| f.dconf.lock().unwrap().get(CURSOR_THEME).cloned();

    crate::serve::step(&cfg, &env, &engine);
    assert_eq!(
        hyprctl(&fake),
        ["command hyprctl setcursor spectra-cursor-a 32"]
    );
    assert_eq!(db(&fake).as_deref(), Some("'spectra-cursor-a'"));

    // The picker's preview: no cursor render, the key stays.
    let mut preview = spectra_theme("#00ff00");
    preview.preview = true;
    std::fs::write(&theme, preview.to_json()).unwrap();
    for pass in [crate::preview::Pass::Quick, crate::preview::Pass::Slow] {
        crate::serve::step_pass(&cfg, &env, &engine, pass);
    }
    assert_eq!(hyprctl(&fake).len(), 1);
    assert_eq!(db(&fake).as_deref(), Some("'spectra-cursor-a'"));

    // The pick.
    std::fs::write(&theme, spectra_theme("#00ff00").to_json()).unwrap();
    crate::serve::step(&cfg, &env, &engine);
    assert_eq!(
        hyprctl(&fake)[1],
        "command hyprctl setcursor spectra-cursor-b 32"
    );
    assert_eq!(db(&fake).as_deref(), Some("'spectra-cursor-b'"));

    // A Home Manager switch writes your cursor theme into dconf: ours goes back.
    fake.dconf
        .lock()
        .unwrap()
        .insert(CURSOR_THEME.into(), "'mine'".into());
    crate::cli::after_switch(&[format!("{CURSOR_THEME}='mine'")], &env, &engine);
    assert_eq!(db(&fake).as_deref(), Some("'spectra-cursor-b'"));

    // `off`: yours back, the files gone.
    engine.off(&crate::serve::fallback_of(&cfg), &[]);
    assert_eq!(
        hyprctl(&fake).last().unwrap(),
        "command hyprctl setcursor mine 32"
    );
    assert_eq!(db(&fake), None, "unset before theming");
    assert!(!out.root().join("share/icons/spectra-cursor").exists());
    assert!(out.manifest().cursor.is_none());

    // On again, then the target dropped from the config: the same way back.
    out.set_off(false).unwrap();
    crate::serve::step(&cfg, &env, &engine);
    assert!(out.root().join("share/icons/spectra-cursor").exists());
    std::fs::write(config.join("spectra/theming.toml"), "[targets.kitty]\n").unwrap();
    crate::serve::step(&load(), &env, &engine);
    assert_eq!(
        hyprctl(&fake).last().unwrap(),
        "command hyprctl setcursor mine 32"
    );
    assert_eq!(db(&fake), None);
    assert!(out.manifest().cursor.is_none());
    assert!(
        !out.root()
            .join("share/icons/spectra-cursor-a/cursors/default")
            .exists()
    );
}
