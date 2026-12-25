use super::*;

#[test]
fn catppuccin_colours_become_theme_tags() {
    let svg = r##"<path style="fill:#24273a;stroke:#CAD3F5"/><path fill="#b7bdf8"/><path fill="#000" opacity=".2"/><g fill="#333333"/><x c="#24273aff"/>"##;
    assert_eq!(
        template(svg),
        r##"<path style="fill:{{base00}};stroke:{{base05}}"/><path fill="{{primary}}"/><path fill="#000" opacity=".2"/><g fill="#333333"/><x c="#24273aff"/>"##
    );
    // Latte's and Mocha's values too: any flavour is a source.
    assert_eq!(
        template("#eff1f5 #4c4f69 #cdd6f4"),
        "{{base00}} {{base05}} {{base05}}"
    );
    assert_eq!(template("#ed8796 #a6da95"), "{{base08}} {{base0B}}");
}

#[test]
fn every_mapped_colour_is_a_render_tag() {
    let theme = spectra_theme_file::ThemeFile {
        base16: (0..16)
            .map(|i| (format!("base0{i:X}"), "#123456".to_string()))
            .collect(),
        colours: [("primary".to_string(), "#abcdef".to_string())].into(),
        ..Default::default()
    };
    for c in colours() {
        let out = crate::render::render(&format!("{{{{{c}}}}}"), &theme).unwrap();
        assert!(out.starts_with('#'), "{c}");
    }
}

#[test]
fn names_and_files() {
    assert_eq!(slot_theme("a"), "spectra-cursor-a");
    assert_eq!(slot_dir("b"), "share/icons/spectra-cursor-b");
    assert_eq!(other("a"), "b");
    assert_eq!(other("b"), "a");
    for f in [
        "share/icons/spectra-cursor",
        "share/icons/spectra-cursor-a/manifest.hl",
        "share/icons/spectra-cursor-b/index.theme",
        "share/icons/spectra-cursor-a/hyprcursors/default.hlc",
        "share/icons/spectra-cursor-a/cursors/left_ptr",
        "share/icons/spectra-cursor-a/cursors_scalable/wait/wait-01.svg",
    ] {
        assert!(is_file(f), "{f}");
        assert!(crate::targets::valid_file(f), "{f}");
    }
    for f in [
        "share/icons/spectra-cursor-c/manifest.hl",
        "share/icons/spectra-cursor-a/other",
        "share/icons/spectra-cursor-a/cursors/../x",
        "share/icons/spectra-cursor-a/cursors/.x",
        "share/icons/spectra-cursor-a/hyprcursors/x.svg",
        "share/icons/spectra-cursor-a/cursors_scalable/a/b/c",
        "share/icons/spectra-cursor-a/cursors_scalable/.x",
        "share/icons/spectra-cursor-a",
    ] {
        assert!(!is_file(f), "{f}");
    }
}

#[test]
fn config_checks() {
    let ok = Cursor {
        size: Some(32),
        fallback: Some("catppuccin-macchiato-dark-cursors".into()),
        ..Default::default()
    };
    assert!(ok.validate().is_ok());
    assert_eq!(ok.size(), 32);
    assert_eq!(Cursor::default().size(), 24);
    assert_eq!(Cursor::default().hyprctl(), ["hyprctl"]);
    for bad in [
        Cursor {
            size: Some(4),
            ..Default::default()
        },
        Cursor {
            fallback: Some("a b".into()),
            ..Default::default()
        },
        Cursor {
            fallback: Some(String::new()),
            ..Default::default()
        },
    ] {
        assert!(bad.validate().is_err(), "{bad:?}");
    }
    assert_eq!(xcursor_sizes(24), [24, 36, 48]);
}
