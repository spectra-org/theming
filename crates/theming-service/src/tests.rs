//! 116 rule 6: the whole fake home before and after; and the source rule
//! that only `out` writes and nothing touches a terminal.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::Path;

use crate::engine::Engine;
use crate::engine::tests::{Fake, spectra_theme};
use crate::out::Out;

/// Every file and directory under `root` with its content (links as their target).
pub(crate) fn snapshot(root: &Path) -> BTreeMap<String, String> {
    let mut m = BTreeMap::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            let rel = p.strip_prefix(root).unwrap().to_string_lossy().to_string();
            let meta = std::fs::symlink_metadata(&p).unwrap();
            if meta.is_symlink() {
                m.insert(
                    rel,
                    format!("-> {}", std::fs::read_link(&p).unwrap().display()),
                );
            } else if meta.is_dir() {
                m.insert(rel, "<dir>".into());
                stack.push(p);
            } else {
                m.insert(
                    rel,
                    std::fs::read_to_string(&p).unwrap_or_else(|_| "<binary>".into()),
                );
            }
        }
    }
    m
}

#[test]
fn the_home_is_identical_after_serve_off_and_revert() {
    let d = tempfile::tempdir().unwrap();
    let home = d.path().to_path_buf();
    let state = home.join(".local/state");
    let config = home.join(".config");
    // A home like yours: app configs (Nix links and plain files), Spectra's
    // theme.json, a theming config with every built-in and a fallback dir.
    for (f, text) in [
        (
            ".config/kitty/kitty.conf",
            "include stylix.conf\ninclude ~/.local/state/spectra/theming/kitty.conf\n",
        ),
        (".config/btop/btop.conf", "color_theme = \"stylix\"\n"),
        (
            ".config/btop/themes/stylix.theme",
            "theme[main_bg]=\"#24273a\"\n",
        ),
        (
            ".config/tmux/tmux.conf",
            "source-file -q ~/.local/state/spectra/theming/tmux.conf\n",
        ),
        (".config/fish/fish_variables", "SETUVAR x:1\n"),
        (
            ".config/fish/config.fish",
            "function __spectra_theming --on-event fish_prompt\nend\n",
        ),
        (
            ".config/starship.toml",
            "palette = \"catppuccin_macchiato\"\n",
        ),
        (
            "starship-template.toml",
            "palette = \"spectra\"\n[palettes.spectra]\nblue = \"{{base0D}}\"\n",
        ),
        (".local/state/other-app/state.json", "{}"),
        (
            ".local/share/PrismLauncher/themes/Catppuccin-Macchiato/theme.json",
            "{}",
        ),
        ("fallback/prism/theme.json", "{\"name\":\"Spectra\"}"),
        ("fallback/kitty.conf", "background #24273a\n"),
        ("fallback/tmux.conf", "set -g status-style fg=#cad3f5\n"),
        ("fallback/hyprland.lua", "hl.config({})\n"),
        ("fallback/obsidian/spectra.css", "/* off */\n"),
        (
            "Obsidian/main/.obsidian/appearance.json",
            "{\"cssTheme\":\"Catppuccin\",\"enabledCssSnippets\":[\"spectra\"]}",
        ),
        ("Obsidian/main/.obsidian/snippets/mine.css", "body{}\n"),
        (".config/vesktop/settings.json", "{}"),
        (".config/vesktop/themes/stylix.theme.css", "/* stylix */\n"),
        (
            "fallback/gtk.css",
            "@define-color accent_bg_color #8aadf4;\n",
        ),
        (
            ".config/gtk-4.0/gtk.css",
            "@define-color accent_bg_color #8aadf4;\n@import url(\"file:///h/.local/state/spectra/theming/gtk.css\");\n",
        ),
    ] {
        let p = home.join(f);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
    std::os::unix::fs::symlink(
        home.join(".config/btop/themes/stylix.theme"),
        home.join("fallback/btop.theme"),
    )
    .unwrap();
    std::fs::create_dir_all(state.join("spectra")).unwrap();
    std::fs::write(
        state.join("spectra/theme.json"),
        spectra_theme("#ff8800").to_json(),
    )
    .unwrap();
    std::fs::create_dir_all(config.join("spectra")).unwrap();
    std::fs::write(
        config.join("spectra/theming.toml"),
        format!(
            "fallback = {:?}\nobsidian.vaults = [\"Obsidian/main\"]\n[targets.kitty]\n[targets.btop]\n[targets.tmux]\n[targets.hyprland]\n[targets.vesktop]\n[targets.fish]\n[targets.nvim]\n[targets.obsidian]\n[targets.gtk]\n[targets.signal]\n[targets.element]\n[targets.prism]\n[targets.icons]\n[targets.starship]\ntemplate = {:?}\n",
            home.join("fallback"),
            home.join("starship-template.toml")
        ),
    )
    .unwrap();
    // An installed app's icon template, as its package puts it (the kit's installIcon).
    let templates = home.join(".local/share/icons/spectra-templates");
    std::fs::create_dir_all(&templates).unwrap();
    std::fs::write(
        templates.join("spectra-music.svg"),
        "<svg fill=\"{{icon-ink}}\"/>\n",
    )
    .unwrap();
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
        spectra_theming_core::config::load_in(&env, &spectra_theming_core::config::source(&env))
            .unwrap();

    crate::serve::step(&cfg, &env, &engine);
    let during = snapshot(&home);
    let changed: Vec<_> = during
        .keys()
        .filter(|k| before.get(*k) != during.get(*k))
        .collect();
    assert!(!changed.is_empty());
    let copies = [
        "Obsidian/main/.obsidian/snippets/spectra.css",
        ".config/vesktop/themes/spectra.theme.css",
        ".local/share/PrismLauncher/themes/Spectra/theme.json",
        ".local/share/PrismLauncher/themes/Spectra",
    ];
    for k in &changed {
        assert!(
            k.starts_with(".local/state/spectra/theming") || copies.contains(&k.as_str()),
            "wrote outside: {k}"
        );
    }
    for f in [
        "fish.fish",
        "nvim.lua",
        "starship.toml",
        "signal.css",
        "element.css",
        "share/icons/hicolor/scalable/apps/spectra-music.svg",
    ] {
        assert!(
            during.contains_key(&format!(".local/state/spectra/theming/{f}")),
            "{f}"
        );
    }
    assert!(during[".local/state/spectra/theming/starship.toml"].contains("blue = \"#ff8800\""));
    assert_eq!(
        fake.calls().len(),
        4,
        "kitty, btop, tmux, hyprland reloaded"
    );
    // Real files where the apps watch: Obsidian and Vencord see their rewrites.
    let snippet = home.join(copies[0]);
    let theme = home.join(copies[1]);
    assert!(!snippet.is_symlink() && !theme.is_symlink());
    assert!(during[copies[0]].contains("--background-primary"));
    assert_eq!(
        during[copies[1]],
        during[".local/state/spectra/theming/vesktop/spectra.theme.css"]
    );

    // Prism's copy is the Spectra theme; Prism makes a resources folder in it.
    let prism = home.join(copies[2]);
    assert_eq!(
        during[copies[2]],
        during[".local/state/spectra/theming/prism/theme.json"]
    );
    std::fs::create_dir(home.join(".local/share/PrismLauncher/themes/Spectra/resources")).unwrap();

    let targets = cfg.targets().unwrap();
    engine.off(
        &crate::serve::fallback_of(&cfg),
        &crate::serve::copies(&cfg, &env, &targets, &out),
    );
    assert!(!snippet.exists() && !theme.exists(), "off: the copies go");
    assert!(
        !out.root()
            .join("share/icons/hicolor/scalable/apps/spectra-music.svg")
            .exists(),
        "off: the packaged icons again"
    );
    assert_eq!(
        std::fs::read_to_string(&prism).unwrap(),
        "{\"name\":\"Spectra\"}",
        "off: a pointer's copy keeps the fallback"
    );
    engine.revert();
    assert_eq!(
        snapshot(&home),
        before,
        "nothing left, nothing else touched"
    );
}

/// Writes only through `out.rs`; no terminal device anywhere.
#[test]
fn only_out_writes_and_nothing_opens_a_terminal() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let writes = [
        "fs::write",
        "File::create",
        "OpenOptions",
        "create_dir",
        "fs::rename",
        "remove_file",
        "remove_dir",
        "symlink(",
        "set_permissions",
    ];
    let mut stack = vec![src.clone()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
                continue;
            }
            let rel = p.strip_prefix(&src).unwrap().to_string_lossy().to_string();
            let text = std::fs::read_to_string(&p).unwrap();
            let code = text.split("#[cfg(test)]").next().unwrap();
            if rel.ends_with("tests.rs") {
                continue;
            }
            for needle in ["/dev/pts", "/dev/tty", "\\x1b]", "\\u{1b}"] {
                assert!(!text.contains(needle), "{rel}: {needle}");
            }
            if rel != "out.rs" {
                for w in writes {
                    assert!(!code.contains(w), "{rel} writes ({w}); only out.rs may");
                }
            }
        }
    }
}
