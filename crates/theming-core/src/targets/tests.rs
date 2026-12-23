use super::*;
use crate::render::render;

#[test]
fn every_builtin_renders_from_a_spectra_theme() {
    let t = spectra_theme_file::ThemeFile::parse(
        &serde_json::json!({
            "version": 1,
            "colours": serde_json::from_str::<serde_json::Value>(
                include_str!("../../../../schemes/catppuccin-macchiato.json")
            ).unwrap(),
        })
        .to_string(),
    )
    .unwrap();
    for n in BUILTIN {
        let b = builtin(n).unwrap();
        assert!(valid_file(&b.file), "{n}");
        let out = render(&b.template, &t).unwrap_or_else(|e| panic!("{n}: {e}"));
        // Signal's and Prism's Catppuccin themes and Stylix's qutebrowser
        // mapping use no blue: their surface, qutebrowser's green; teams
        // only the mode.
        let want = match n {
            "signal" | "prism" => "363a4f",
            "qutebrowser" => "a6da95",
            "teams" => "spectra-mode: dark",
            _ => "8aadf4",
        };
        assert!(out.contains(want), "{n}: has {want}");
    }
    assert!(builtin("nope").is_none());
    for n in ["fish", "tmux", "starship"] {
        let out = render(ansi_template(n).unwrap(), &t).unwrap_or_else(|e| panic!("{n}: {e}"));
        assert!(
            !out.lines()
                .filter(|l| !l.starts_with('#'))
                .any(|l| l.contains('#')),
            "{n}: no hex colour"
        );
    }
    assert!(ansi_template("btop").is_none() && ansi_template("nvim").is_none());
}

/// The Catppuccin-derived templates give Catppuccin Macchiato's exact
/// colours with the shipped scheme (what Signal and Prism showed before).
#[test]
fn catppuccin_templates_match_macchiato() {
    let t = spectra_theme_file::ThemeFile::parse(
        &serde_json::json!({
            "version": 1,
            "base16": serde_json::from_str::<serde_json::Value>(
                include_str!("../../../../schemes/catppuccin-macchiato.base16.json")
            ).unwrap(),
        })
        .to_string(),
    )
    .unwrap();
    let prism = render(&builtin("prism").unwrap().template, &t).unwrap();
    let v: serde_json::Value = serde_json::from_str(&prism).expect("valid JSON");
    assert_eq!(v["name"], PRISM_THEME);
    assert_eq!(v["colors"]["Base"], "#1e2030");
    assert_eq!(v["colors"]["Highlight"], "#b7bdf8");
    assert_eq!(v["colors"]["fadeColor"], "#6e738d");
    let signal = render(&builtin("signal").unwrap().template, &t).unwrap();
    assert!(
        signal.contains(":root .dark-theme .NavTabs {\n  background-color: #1e2030 !important;")
    );
    assert!(signal.contains("#5b6078") && !signal.contains("{{"));
}

/// The qutebrowser hook reads only `config.set("key", "value")` lines
/// (it never runs the file); the mode follows Spectra's.
#[test]
fn qutebrowser_is_plain_config_set_lines() {
    let t = spectra_theme_file::ThemeFile::parse(
        &serde_json::json!({
            "version": 1,
            "mode": "light",
            "base16": serde_json::from_str::<serde_json::Value>(
                include_str!("../../../../schemes/catppuccin-macchiato.base16.json")
            ).unwrap(),
        })
        .to_string(),
    )
    .unwrap();
    let out = render(&builtin("qutebrowser").unwrap().template, &t).unwrap();
    let mut keys = Vec::new();
    for line in out.lines().filter(|l| !l.starts_with('#')) {
        let inner = line
            .strip_prefix("config.set(\"")
            .and_then(|l| l.strip_suffix("\")"))
            .unwrap_or_else(|| panic!("not a config.set line: {line:?}"));
        let (key, value) = inner.split_once("\", \"").expect("two strings");
        assert!(!value.contains('"') && !value.is_empty(), "{line}");
        keys.push(key);
    }
    assert!(keys.len() > 90 && keys.contains(&"colors.tabs.selected.odd.bg"));
    assert!(out.contains("config.set(\"colors.webpage.preferred_color_scheme\", \"light\")"));
    assert!(out.contains("config.set(\"colors.statusbar.normal.bg\", \"#24273a\")"));
}

/// The Zen loader sets web pages' `prefers-color-scheme` from this line.
#[test]
fn zen_says_its_mode_on_the_first_line() {
    let css = builtin("zen").unwrap().template;
    assert!(css.starts_with("/* spectra-mode: {{mode}} */\n"));
}

/// Zen's library (Spaces, History, Boosts) draws in `--toolbar-color-scheme`
/// and gives each space card its space's gradient and scheme inline: both
/// follow Spectra's mode, so a light Spectra over a dark space has no dark
/// card or dark-scheme icons (`tools/zen-theming-test/run.sh` audits it).
#[test]
fn zen_library_follows_the_mode() {
    let css = builtin("zen").unwrap().template;
    assert!(css.contains("    --toolbar-color-scheme: {{mode}} !important;\n"));
    let card = css
        .split("    .zen-library-space {\n")
        .nth(1)
        .expect("a card rule");
    let card = &card[..card.find("\n    }").unwrap()];
    for decl in [
        "color-scheme: {{mode}} !important;",
        "--zen-main-browser-background: {{base01}} !important;",
        "--toolbox-textcolor: {{base05}} !important;",
    ] {
        assert!(card.contains(decl), "{decl}");
    }
    assert!(css.contains("#zenBoostWindow:not(#spectra) {"));
}

/// Vimium's Vomnibar frame covers the page below the bar: Firefox paints a
/// frame opaque when its document's colour scheme differs from the
/// embedder's, so the sheet sets colours, never `color-scheme`.
#[test]
fn vimium_never_sets_a_colour_scheme() {
    let css = builtin("vimium").unwrap().template;
    assert!(!css.contains("color-scheme:") && !css.contains("{{mode}}"));
    assert!(css.contains(":root,\n  body {\n    background: transparent !important;"));
    // Custom CSS paints the list: every row needs its own background.
    assert!(
        css.contains("  #vomnibar ul,\n  #vomnibar li {\n    background: {{surfaceContainer}}")
    );
}

/// The terminal apps' static themes (`palette`, set by the
/// Home Manager module) name palette indices only, the 16 colours plus
/// the kitty target's 16-21, so kitty's live palette recolours them.
#[test]
fn palette_themes_name_only_palette_indices() {
    let files = [
        ("atuin", include_str!("../../../../palette/atuin.toml")),
        ("lsd", include_str!("../../../../palette/lsd-colors.yaml")),
    ];
    let kitty: Vec<u8> = ["00", "01", "02", "03", "04", "05", "06", "07"]
        .iter()
        .chain(&["08", "09", "0A", "0B", "0C", "0D", "0E", "0F"])
        .filter_map(|b| crate::render::ansi(&format!("base{b}")))
        .collect();
    for (name, text) in files {
        let mut seen = 0;
        for line in text.lines().filter(|l| !l.trim_start().starts_with('#')) {
            assert!(!line.contains('#'), "{name}: a hex colour in {line:?}");
            let value = line.split([':', '=']).nth(1).map(str::trim).unwrap_or("");
            let value = value
                .trim_matches('"')
                .trim_start_matches("@ansi_(")
                .trim_end_matches(')');
            if let Ok(i) = value.parse::<u8>() {
                assert!(kitty.contains(&i), "{name}: {i} is not a palette index");
                seen += 1;
            }
        }
        assert!(seen > 10, "{name}: read its colours");
    }
}

/// The file names are a public contract (README "Paths"): configs outside
/// Home Manager name them. Changing one breaks those configs.
#[test]
fn file_names_are_the_public_contract() {
    let files: Vec<(&str, String)> = BUILTIN
        .iter()
        .map(|n| (*n, builtin(n).unwrap().file))
        .collect();
    let want = [
        ("kitty", "kitty.conf"),
        ("btop", "btop.theme"),
        ("tmux", "tmux.conf"),
        ("hyprland", "hyprland.lua"),
        ("vesktop", "vesktop/spectra.theme.css"),
        ("fish", "fish.fish"),
        ("nvim", "nvim.lua"),
        ("starship", "starship.toml"),
        ("obsidian", "obsidian/spectra.css"),
        ("gtk", "gtk.css"),
        ("zen", "zen.css"),
        ("signal", "signal.css"),
        ("element", "element.css"),
        ("teams", "teams.css"),
        ("prism", "prism/theme.json"),
        ("vimium", "vimium.css"),
        ("qutebrowser", "qutebrowser.py"),
    ];
    assert_eq!(
        files,
        want.map(|(n, f)| (n, f.to_string())).to_vec(),
        "also update README, the Nix `files` option and 116"
    );
}

#[test]
fn file_names_stay_inside() {
    for ok in ["a.conf", "vesktop/x.css"] {
        assert!(valid_file(ok), "{ok}");
    }
    for bad in ["", "/etc/x", "../x", "a/../b", "a/b/c", ".hidden", "a//b"] {
        assert!(!valid_file(bad), "{bad}");
    }
}
