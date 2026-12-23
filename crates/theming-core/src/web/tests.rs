use std::collections::BTreeMap;

use spectra_theme_file::ThemeFile;

use super::*;

pub const STYLE: &str = r#"/* ==UserStyle==
@name Demo Catppuccin
@preprocessor less
@var select lightFlavor "Light Flavor" ["latte:Latte*", "mocha:Mocha"]
@var select darkFlavor "Dark Flavor" ["latte:Latte", "mocha:Mocha*"]
@var select accentColor "Accent" ["mauve:Mauve*", "blue:Blue"]
@var checkbox zen "Zen" 0
==/UserStyle== */

@import "https://userstyles.catppuccin.com/lib/std/v1.less";
"#;

pub fn theme(mode: &str, blue: &str) -> ThemeFile {
    let mut base16: BTreeMap<String, String> = (0..16)
        .map(|i| (format!("base0{i:X}"), format!("#0{i:X}0{i:X}0{i:X}")))
        .collect();
    base16.insert("base0D".into(), blue.into());
    ThemeFile {
        version: 1,
        mode: mode.into(),
        base16,
        ..Default::default()
    }
}

pub fn spec() -> Spec {
    Spec {
        styles: vec!["demo".into()],
        accent: "blue".into(),
        options: BTreeMap::from([("demo".into(), BTreeMap::from([("zen".into(), "1".into())]))]),
        userstyles: "/u".into(),
        mail: Default::default(),
        lessc: "lessc".into(),
    }
}

#[test]
fn the_source_sets_options_reads_the_lib_locally_and_overrides_every_flavour() {
    let s = source(&spec(), "demo", STYLE, &theme("dark", "#ff0000")).unwrap();
    for line in [
        "@lightFlavor: macchiato;",
        "@darkFlavor: macchiato;",
        "@accentColor: blue;",
        "@zen: 1;",
        "@import \"/u/lib/std/v1.less\";",
    ] {
        assert!(s.contains(line), "{line} in\n{s}");
    }
    assert!(!s.contains("https://"), "nothing from the network");
    let map = s.lines().find(|l| l.starts_with("@catppuccin: ")).unwrap();
    for f in ["latte", "frappe", "macchiato", "mocha"] {
        assert!(map.contains(&format!("@{f}: {{")), "{f}");
    }
    assert_eq!(map.matches("@blue: #ff0000;").count(), 4);
    let filters = s
        .lines()
        .find(|l| l.starts_with("@catppuccin-filters: "))
        .unwrap();
    assert!(filters.contains("flood-color='%23ff0000'"));
    // After the style (and the lib it imports): the last definition wins.
    assert!(s.find("@catppuccin: ").unwrap() > s.find("@import").unwrap());

    let light = source(&spec(), "demo", STYLE, &theme("light", "#ff0000")).unwrap();
    assert!(light.contains("@darkFlavor: latte;"));
    assert!(source(&spec(), "demo", STYLE, &ThemeFile::default()).is_none());
}

#[test]
fn the_sheet_says_where_it_is_from_and_makes_everything_important() {
    let s = sheet(&[("demo".into(), "a { color: red; }".into())], "light");
    assert!(
        s.starts_with("/* spectra-mode: light */\n"),
        "the loader reads it"
    );
    assert!(s.contains("catppuccin/userstyles"));
    assert!(s.contains("/* demo */\na { color: red !important; }"));
}

#[test]
fn config_is_checked() {
    let mut w = Web::default();
    assert!(w.validate().is_ok());
    assert!(w.spec().is_none(), "needs the userstyles");
    w.styles = vec!["../etc".into()];
    assert!(w.validate().is_err());
    w.styles = vec!["proton".into()];
    w.accent = "orange".into();
    assert!(w.validate().is_err());
    w.accent = "mauve".into();
    w.options = BTreeMap::from([(
        "proton".into(),
        BTreeMap::from([("a;b".into(), "1".into())]),
    )]);
    assert!(w.validate().is_err());
    w.options.clear();
    w.userstyles = Some("/u".into());
    assert_eq!(w.spec().unwrap().lessc, std::path::PathBuf::from("lessc"));
}

#[test]
fn mail_rules_follow_the_proton_style_to_its_sites_only() {
    let proton = format!("{STYLE}\n@-moz-document domain(\"proton.me\") {{ a {{}} }}");
    let t = theme("dark", "#ff0000");
    let e = extra(&spec(), "proton", &proton, &t).unwrap();
    assert!(e.starts_with("@-moz-document domain(\"proton.me\") {"));
    assert!(e.contains("#proton-root"));
    assert!(extra(&spec(), "github", &proton, &t).is_none());
    let mut off = spec();
    off.mail = mail::Mail::Original;
    assert!(extra(&off, "proton", &proton, &t).is_none());
}

#[test]
fn nixos_search_leftovers_follow_its_style_to_its_sites_only() {
    let style = format!("{STYLE}\n@-moz-document domain(\"search.nixos.org\") {{ a {{}} }}");
    let mut t = theme("light", "#ff0000");
    let e = extra(&spec(), "nixos-search", &style, &t).unwrap();
    assert!(e.starts_with("@-moz-document domain(\"search.nixos.org\") {"));
    assert!(e.contains("--result-item-show-more-background"));
    assert!(extra(&spec(), "nixos-manual", &style, &t).is_none());
    t.base16.clear();
    assert!(extra(&spec(), "nixos-search", &style, &t).is_none());
}
