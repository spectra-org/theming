use super::*;

#[test]
fn own_file_is_on_and_lists_targets() {
    let c = parse(
        r#"
fallback = "/fb"
[targets.kitty]
[targets.btop]
fallback = "/stylix/btop.theme"
[targets.tmux]
enable = false
"#,
    )
    .unwrap();
    assert!(c.enable);
    let ts = c.targets().unwrap();
    let names: Vec<_> = ts.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, ["btop", "kitty"], "tmux is off, sorted by name");
    assert_eq!(ts[0].fallback, Some("/stylix/btop.theme".into()));
    assert_eq!(ts[1].fallback, Some("/fb/kitty.conf".into()));
    assert_eq!(ts[0].kind, Kind::Pointer);
}

#[test]
fn previews_follow_by_default_after_a_rest() {
    let c = parse("").unwrap();
    assert_eq!(c.preview, Preview::All);
    assert_eq!(c.preview_delay().as_millis(), 300);
    let c = parse("preview = \"fast\"\npreview_delay_ms = 500").unwrap();
    assert_eq!(c.preview, Preview::Fast);
    assert_eq!(c.preview_delay().as_millis(), 500);
    assert_eq!(parse("preview = \"none\"").unwrap().preview, Preview::None);
    assert!(parse("preview = \"some\"").is_err());
    assert!(parse("preview_delay_ms = 9000").is_err());
}

#[test]
fn nothing_listed_runs_nothing() {
    assert!(parse("").unwrap().targets().unwrap().is_empty());
    assert!(!Config::default().enable, "off as [theming] until set");
}

#[test]
fn own_targets_need_template_and_a_file_inside() {
    let d = tempfile::tempdir().unwrap();
    let tpl = d.path().join("t.txt");
    std::fs::write(&tpl, "c={{base00}}").unwrap();
    let ok = format!(
        "[targets.mine]\ntemplate = {:?}\nfile = \"mine.conf\"\nreload = [\"true\"]\n",
        tpl
    );
    let t = &parse(&ok).unwrap().targets().unwrap()[0];
    assert_eq!(t.template, "c={{base00}}");
    assert_eq!(t.reload, Reload::Command(vec!["true".into()]));
    assert_eq!(t.kind, Kind::Include);
    for bad in [
        "[targets.mine]\nfile = \"x\"\n".to_string(),
        format!("[targets.mine]\ntemplate = {tpl:?}\nfile = \"../x\"\n"),
        format!("[targets.mine]\ntemplate = {tpl:?}\nfile = \"/etc/x\"\n"),
        "[targets.kitty]\nkind = \"pointer\"\n".into(),
        "[targets.kitty]\nreload = []\n".into(),
        "[targets.\"a b\"]\n".into(),
        "[targets.kitty]\ncolour = 1\n".into(),
        "[targets.starship]\n".into(),
        "[targets.btop]\ncolours = \"ansi\"\n".into(),
        "[targets.tmux]\ncolours = \"hex\"\n".into(),
    ] {
        assert!(parse(&bad).is_err(), "{bad}");
    }
}

#[test]
fn terminal_targets_use_palette_indices_unless_truecolor() {
    let c =
        parse("[targets.tmux]\n[targets.fish]\ncolours = \"truecolor\"\n[targets.btop]\n").unwrap();
    let ts = c.targets().unwrap();
    let tpl = |n: &str| ts.iter().find(|t| t.name == n).unwrap().template.clone();
    assert!(
        tpl("tmux").contains("colour{{base0D-ansi}}"),
        "ansi by default"
    );
    assert!(
        tpl("fish").contains("{{base0D-hex}}"),
        "truecolor kept as the option"
    );
    assert!(tpl("btop").contains("{{base0D"), "btop has hex only");
}

#[test]
fn icons_expand_to_one_target_per_icon() {
    let data = tempfile::tempdir().unwrap();
    let t = data.path().join(crate::icons::TEMPLATES);
    std::fs::create_dir_all(&t).unwrap();
    std::fs::write(t.join("spectra-music.svg"), "<svg fill=\"{{icon-ink}}\"/>").unwrap();
    let mut c = parse("[targets.icons]\n[icons]\nstyle = \"tonal\"\n").unwrap();
    c.icon_dirs = vec![data.path().into()];
    let ts = c.targets().unwrap();
    let names: Vec<_> = ts.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, ["icons:spectra-browser", "icons:spectra-music"]);
    assert!(ts[0].template.contains("{{primaryContainer}}"), "tonal");
    assert!(
        ts.iter()
            .all(|t| t.fallback.is_none() && t.kind == Kind::Include)
    );
    let c = parse("fallback = \"/fb\"\n[targets.icons]\n").unwrap();
    let ts = c.targets().unwrap();
    assert!(ts[0].template.contains("{{base0D}}"), "primary by default");
    assert!(
        ts[0].fallback.is_none(),
        "a missing icon is the packaged one"
    );
    for bad in [
        "[targets.icons]\nfile = \"x.svg\"\n",
        "[targets.icons]\nkind = \"pointer\"\n",
        "[icons]\nstyle = \"loud\"\n",
    ] {
        assert!(parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn dconf_renders_nothing_and_wants_keys_only_while_on() {
    let c = parse(
        "[targets.dconf]\n[icons.variants]\nlight = \"Papirus-Light\"\ndark = \"Papirus-Dark\"\n",
    )
    .unwrap();
    assert!(c.targets().unwrap().is_empty(), "no file of its own");
    let want = c.dconf_want("light").unwrap();
    assert_eq!(want.len(), 2);
    assert_eq!(want[1].1, "'Papirus-Light'");
    assert_eq!(c.dconf.command(), ["dconf"]);
    let off = parse("[targets.dconf]\nenable = false\n").unwrap();
    assert_eq!(off.dconf_want("dark"), None);
    let cmd = parse("[targets.dconf]\n[dconf]\ncommand = \"/x/dconf\"\n").unwrap();
    assert_eq!(cmd.dconf.command(), ["/x/dconf"]);
    for bad in [
        "[targets.dconf]\nfile = \"x\"\n",
        "[icons.variants]\nlight = \"a\"\ndark = \"b\"\n",
        "[targets.dconf]\n[icons.variants]\nlight = \"\"\ndark = \"b\"\n",
        "[targets.dconf]\n[icons.variants]\nlight = \"a\"\n",
    ] {
        assert!(parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn zen_gets_the_light_frames_block_for_its_sites() {
    let css = |toml: &str| parse(toml).unwrap().targets().unwrap()[0].template.clone();
    let dflt = css("[targets.zen]\n[zen]\nlight_frames = [\"mail.proton.me\"]");
    assert!(dflt.contains("@-moz-document domain(\"mail.proton.me\") {"));
    assert!(dflt.contains("color-scheme: light !important"));
    let own = css("[targets.zen]\n[zen]\nlight_frames = [\"mail.example.org\"]");
    assert!(own.contains("domain(\"mail.example.org\")") && !own.contains("proton"));
    let none = css("[targets.zen]");
    assert!(!none.contains("@-moz-document domain") && !none.contains("light !important"));
    assert!(parse("[zen]\nlight_frames = [\"x\\\") {}\"]").is_err());
}
