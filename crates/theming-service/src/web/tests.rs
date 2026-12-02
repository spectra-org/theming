use std::collections::BTreeMap;
use std::path::Path;

use spectra_theming_core::targets::builtin;
use spectra_theming_core::web::{FILE, Spec, TARGET};

use crate::engine::Engine;
use crate::engine::tests::{Fake, spectra_theme};
use crate::out::Out;
use crate::reload::{Runner, System};

const STYLE: &str = include_str!("testdata/spectra-test/catppuccin.user.less");

/// Catppuccin's lib API (lib/std/v1.less) with a few colours: enough to
/// see that Spectra's palette replaces the flavours'.
const LIB: &str = "
@catppuccin: { @latte: { @blue: #1e66f5; @base: #eff1f5; @text: #4c4f69; @mauve: #8839ef; };
  @mocha: { @blue: #89b4fa; @base: #1e1e2e; @text: #cdd6f4; @mauve: #cba6f7; }; };
@catppuccin-filters: { @latte: { @blue: invert(1); }; @mocha: { @blue: invert(1); }; };
#lib {
  .palette() {
    @blue: @catppuccin[@@flavor][@blue];
    @base: @catppuccin[@@flavor][@base];
    @text: @catppuccin[@@flavor][@text];
    @accent: @catppuccin[@@flavor][@@accentColor];
    @blue-filter: @catppuccin-filters[@@flavor][@blue];
  }
  .defaults() {
    color-scheme: if(@flavor = latte, light, dark);
    ::selection { background-color: fade(@accent, 30%); }
  }
}
";

fn checkout(dir: &Path, styles: &[&str]) -> Spec {
    std::fs::create_dir_all(dir.join("lib/std")).unwrap();
    std::fs::write(dir.join("lib/std/v1.less"), LIB).unwrap();
    for s in styles {
        std::fs::create_dir_all(dir.join("styles").join(s)).unwrap();
        std::fs::write(
            dir.join("styles").join(s).join("catppuccin.user.less"),
            STYLE,
        )
        .unwrap();
    }
    Spec {
        styles: styles.iter().map(|s| s.to_string()).collect(),
        accent: "blue".into(),
        options: BTreeMap::new(),
        userstyles: dir.to_path_buf(),
        mail: Default::default(),
        lessc: "lessc".into(),
    }
}

#[test]
fn renders_follows_the_theme_and_goes_on_off() {
    let d = tempfile::tempdir().unwrap();
    let out = Out::new(d.path().join("state/spectra/theming"));
    let fake = Fake::new(out.root());
    let e = Engine {
        out: &out,
        run: &fake,
    };
    let mut t = builtin(TARGET).unwrap();
    t.web = Some(checkout(&d.path().join("u"), &["spectra-test", "missing"]));
    std::fs::remove_dir_all(d.path().join("u/styles/missing")).unwrap();

    e.apply(&spectra_theme("#ff0000"), std::slice::from_ref(&t), &|_| {
        None
    });
    let css = out.read(FILE).unwrap();
    assert!(
        css.contains("a { color: #ff0000 !important; }"),
        "rendered, important:\n{css}"
    );
    assert!(css.contains("/* spectra-test */") && !css.contains("/* missing */"));
    assert_eq!(fake.calls(), vec!["filter lessc -"], "one style compiled");

    e.apply(&spectra_theme("#00ff00"), std::slice::from_ref(&t), &|_| {
        None
    });
    assert!(out.read(FILE).unwrap().contains("#00ff00 !important"));
    // A picture hovered again: from the cache, no lessc run.
    let runs = fake.calls().len();
    e.apply(&spectra_theme("#ff0000"), std::slice::from_ref(&t), &|_| {
        None
    });
    assert!(out.read(FILE).unwrap().contains("#ff0000 !important"));
    assert_eq!(fake.calls().len(), runs, "cached");

    e.off(&|_| None, &[]);
    assert!(out.read(FILE).is_none(), "off: the loader drops the sheet");
    e.revert();
    assert!(!out.root().exists());
}

#[test]
fn the_docs_style_is_built_in_and_runs_no_lessc() {
    let d = tempfile::tempdir().unwrap();
    let out = Out::new(d.path().join("state/spectra/theming"));
    let fake = Fake::new(out.root());
    let e = Engine {
        out: &out,
        run: &fake,
    };
    let mut t = builtin(TARGET).unwrap();
    t.web = Some(checkout(&d.path().join("u"), &["spectra-docs"]));
    std::fs::remove_dir_all(d.path().join("u/styles/spectra-docs")).unwrap();

    e.apply(&spectra_theme("#ff0000"), std::slice::from_ref(&t), &|_| {
        None
    });
    let css = out.read(FILE).unwrap();
    assert!(css.contains("/* spectra-docs */"), "{css}");
    assert!(css.contains(":root[data-spectra-docs]"));
    assert!(css.contains("--primary: #ff0000 !important;"));
    assert!(fake.calls().is_empty(), "no lessc: {:?}", fake.calls());
}

/// The real lessc on the test style (skipped when it is not on PATH): every
/// flavour is Spectra's, filters paint exactly, nothing stays normal.
#[test]
fn lessc_compiles_a_userstyle_with_spectras_palette() {
    if System
        .filter(&["lessc".into(), "--version".into()], "")
        .is_err()
    {
        eprintln!("skipped: no lessc");
        return;
    }
    let d = tempfile::tempdir().unwrap();
    let spec = checkout(d.path(), &["spectra-test"]);
    let theme = spectra_theme("#ff0000");
    let css = super::render(&spec, &theme, &System).unwrap();
    for want in [
        "@-moz-document domain(\"spectra.test\")",
        "--bg: #24273a !important;",
        "color-scheme: dark !important;",
        "flood-color='%23",
        "background-color: rgba(",
    ] {
        assert!(css.contains(want), "{want} in\n{css}");
    }
    for flavour in ["#1e66f5", "#89b4fa", "#1e1e2e", "invert(1)", "@import"] {
        assert!(!css.contains(flavour), "{flavour} left in\n{css}");
    }
    let rules: Vec<&str> = css
        .lines()
        .filter(|l| l.trim_end().ends_with(';') && l.contains(':'))
        .collect();
    assert!(rules.len() > 4);
    assert!(rules.iter().all(|l| l.contains("!important")), "{css}");

    let mut light = theme;
    light.mode = "light".into();
    let css = super::render(&spec, &light, &System).unwrap();
    assert!(css.contains("color-scheme: light !important;"), "{css}");
}

/// After bumping the pinned catppuccin/userstyles: every style compiles with
/// Spectra's palette (in both modes) and keeps to its sites.
///   SPECTRA_USERSTYLES=<checkout> cargo test -p spectra-theming every_style -- --ignored
#[test]
#[ignore]
fn every_style_compiles() {
    let dir = std::path::PathBuf::from(std::env::var("SPECTRA_USERSTYLES").unwrap());
    let mut styles: Vec<String> = std::fs::read_dir(dir.join("styles"))
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    styles.sort();
    let mut failed = Vec::new();
    for mode in ["dark", "light"] {
        let mut theme = spectra_theme("#ff0000");
        theme.mode = mode.into();
        for s in &styles {
            let spec = Spec {
                styles: vec![s.clone()],
                accent: "blue".into(),
                options: BTreeMap::new(),
                userstyles: dir.clone(),
                mail: Default::default(),
                lessc: "lessc".into(),
            };
            match super::render(&spec, &theme, &System) {
                Ok(css) if css.contains("@-moz-document") && !css.contains("@import") => {}
                Ok(_) => failed.push(format!("{mode} {s}: no @-moz-document or an @import")),
                Err(e) => failed.push(format!("{mode} {s}: {e}")),
            }
        }
    }
    assert!(failed.is_empty(), "{} styles: {failed:#?}", styles.len());
}
