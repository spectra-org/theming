//! `serve::step_pass` and the picker's preview: the quick targets first, the
//! slow ones in their own pass, the pick (or Esc) everything.

use std::collections::BTreeMap;
use std::ffi::OsString;

use crate::engine::Engine;
use crate::engine::tests::{Fake, spectra_theme};
use crate::out::Out;
use crate::preview::Pass;

#[test]
fn a_preview_pass_touches_only_its_targets() {
    let d = tempfile::tempdir().unwrap();
    let home = d.path().to_path_buf();
    let state = home.join(".local/state");
    let config = home.join(".config");
    std::fs::create_dir_all(state.join("spectra")).unwrap();
    std::fs::create_dir_all(config.join("spectra")).unwrap();
    std::fs::write(
        config.join("spectra/theming.toml"),
        "[targets.kitty]\n[targets.gtk]\n",
    )
    .unwrap();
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
    let cfg =
        spectra_theming_core::config::load(&spectra_theming_core::config::source(&env)).unwrap();
    let file = |f: &str| out.read(f).unwrap_or_default();

    crate::serve::step(&cfg, &env, &engine);
    let (kitty, gtk) = (file("kitty.conf"), file("gtk.css"));
    assert!(!kitty.is_empty() && !gtk.is_empty());

    let mut preview = spectra_theme("#00ff00");
    preview.preview = true;
    std::fs::write(&theme, preview.to_json()).unwrap();
    crate::serve::step_pass(&cfg, &env, &engine, Pass::Quick);
    assert_ne!(file("kitty.conf"), kitty, "kitty follows the preview");
    assert_eq!(file("gtk.css"), gtk, "gtk waits");
    crate::serve::step_pass(&cfg, &env, &engine, Pass::Slow);
    assert_ne!(file("gtk.css"), gtk, "then gtk");

    // Esc: the picked colours again, every target.
    std::fs::write(&theme, spectra_theme("#ff8800").to_json()).unwrap();
    crate::serve::step(&cfg, &env, &engine);
    assert_eq!((file("kitty.conf"), file("gtk.css")), (kitty, gtk));
    let n = fake.calls().len();
    crate::serve::step(&cfg, &env, &engine);
    assert_eq!(fake.calls().len(), n, "unchanged: no reload");
}

/// The dconf target follows the mode with the slow pass, and a config that
/// drops it (or turns theming off) puts your value back.
#[test]
fn dconf_follows_the_mode_and_lets_go() {
    use spectra_theming_core::dconf::{COLOR_SCHEME, ICON_THEME};
    let d = tempfile::tempdir().unwrap();
    let home = d.path().to_path_buf();
    let state = home.join(".local/state");
    std::fs::create_dir_all(state.join("spectra")).unwrap();
    let theme = state.join("spectra/theme.json");
    std::fs::write(&theme, spectra_theme("#ff8800").to_json()).unwrap();
    let vars: BTreeMap<&str, OsString> = [
        ("HOME", home.clone().into_os_string()),
        ("XDG_STATE_HOME", state.clone().into_os_string()),
    ]
    .into();
    let env = move |k: &str| vars.get(k).cloned();
    let out = Out::new(spectra_theming_core::paths::out_dir(&env).unwrap());
    let fake = Fake::new(out.root());
    fake.dconf
        .lock()
        .unwrap()
        .insert(COLOR_SCHEME.into(), "'default'".into());
    let engine = Engine {
        out: &out,
        run: &fake,
    };
    let cfg = spectra_theming_core::config::parse(
        "[targets.dconf]\n[icons.variants]\nlight = \"L\"\ndark = \"D\"\n",
    )
    .unwrap();
    let get = |k: &str| fake.dconf.lock().unwrap().get(k).cloned();

    crate::serve::step(&cfg, &env, &engine);
    assert_eq!(get(COLOR_SCHEME).as_deref(), Some("'prefer-dark'"));
    assert_eq!(get(ICON_THEME).as_deref(), Some("'D'"));

    let mut light = spectra_theme("#ff8800");
    light.mode = "light".into();
    light.preview = true;
    std::fs::write(&theme, light.to_json()).unwrap();
    crate::serve::step_pass(&cfg, &env, &engine, Pass::Quick);
    assert_eq!(get(COLOR_SCHEME).as_deref(), Some("'prefer-dark'"), "waits");
    crate::serve::step_pass(&cfg, &env, &engine, Pass::Slow);
    assert_eq!(get(COLOR_SCHEME).as_deref(), Some("'prefer-light'"));
    assert_eq!(get(ICON_THEME).as_deref(), Some("'L'"));

    let dropped = spectra_theming_core::config::parse("[targets.kitty]\n").unwrap();
    crate::serve::step(&dropped, &env, &engine);
    assert_eq!(get(COLOR_SCHEME).as_deref(), Some("'default'"));
    assert_eq!(get(ICON_THEME), None);
    assert!(out.manifest().settings.is_empty());
}
