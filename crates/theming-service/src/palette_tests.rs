//! The palette target's revert: written under serve, gone with off, and the
//! home as before after a revert.

use std::collections::BTreeMap;
use std::ffi::OsString;

use crate::engine::Engine;
use crate::engine::tests::{Fake, spectra_theme};
use crate::out::Out;
use crate::tests::snapshot;

#[test]
fn palette_files_follow_serve_off_and_revert() {
    let d = tempfile::tempdir().unwrap();
    let home = d.path().to_path_buf();
    let state = home.join(".local/state");
    let config = home.join(".config");
    std::fs::create_dir_all(state.join("spectra")).unwrap();
    std::fs::write(
        state.join("spectra/theme.json"),
        spectra_theme("#ff8800").to_json(),
    )
    .unwrap();
    std::fs::create_dir_all(config.join("spectra")).unwrap();
    std::fs::write(config.join("spectra/theming.toml"), "[targets.palette]\n").unwrap();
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
    let yaml = std::fs::read_to_string(out.root().join("palette.yaml")).unwrap();
    let json = std::fs::read_to_string(out.root().join("palette.json")).unwrap();
    assert!(yaml.contains("  base0D: \"#ff8800\""), "{yaml}");
    assert!(json.contains("\"base0D\": \"#ff8800\""), "{json}");
    assert!(fake.calls().is_empty(), "nothing to reload");

    let targets = cfg.targets().unwrap();
    engine.off(
        &crate::serve::fallback_of(&cfg),
        &crate::serve::copies(&cfg, &env, &targets, &out),
    );
    assert!(!out.root().join("palette.yaml").exists() && !out.root().join("palette.json").exists());
    engine.revert();
    assert_eq!(snapshot(&home), before, "nothing left");
}
