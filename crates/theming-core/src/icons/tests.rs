use super::*;
use crate::render::render;
use spectra_theme_file::ThemeFile;

fn catppuccin() -> ThemeFile {
    ThemeFile::parse(
        &serde_json::json!({
            "version": 1,
            "colours": serde_json::from_str::<serde_json::Value>(
                include_str!("../../../../schemes/catppuccin-macchiato.json")
            ).unwrap(),
            "base16": serde_json::from_str::<serde_json::Value>(
                include_str!("../../../../schemes/catppuccin-macchiato.base16.json")
            ).unwrap(),
        })
        .to_string(),
    )
    .unwrap()
}

/// A wallpaper scheme (098) as the daemon writes it: roles, base16 from them.
fn wallpaper() -> ThemeFile {
    let roles = [
        ("primary", "#80d4da"),
        ("onPrimary", "#00373a"),
        ("primaryContainer", "#004f53"),
        ("onPrimaryContainer", "#9cf0f6"),
        ("secondary", "#b1cccd"),
        ("tertiary", "#b6c7ea"),
        ("surface", "#252b2c"),
        ("surfaceContainerHigh", "#303636"),
        ("surfaceContainerHighest", "#3f4949"),
        ("outline", "#899393"),
        ("onSurface", "#dde4e4"),
        ("onSurfaceVariant", "#bec8c9"),
        ("error", "#ffb4ab"),
        ("yellow", "#e2d8a2"),
    ];
    let colours: serde_json::Map<String, serde_json::Value> = roles
        .iter()
        .map(|(k, v)| (k.to_string(), (*v).into()))
        .collect();
    ThemeFile::parse(&serde_json::json!({"version": 1, "colours": colours}).to_string()).unwrap()
}

/// With the shipped Catppuccin the primary style gives the packaged icons'
/// colours: the defaults the kit's `installIcon` gives the packaged icons
/// (`qml/nix/icon.nix` in the kit; keep both tables in step).
#[test]
fn primary_with_catppuccin_is_the_packaged_palette() {
    let slots =
        "{{icon-tile}} {{icon-rim}} {{icon-muted}} {{icon-ink}} {{icon-accent}} {{icon-warm}}";
    let out = render(&template(slots, Style::Primary), &catppuccin()).unwrap();
    assert_eq!(out, "#24273a #494d64 #494d64 #8aadf4 #c6a0f6 #eed49f");
}

#[test]
fn every_icon_renders_in_both_styles() {
    let a = data_dir(&[("spectra-music.svg", APP)]);
    let found = discover(&[a.path().into()]);
    for theme in [catppuccin(), wallpaper()] {
        for style in [Style::Primary, Style::Tonal] {
            for t in targets(style, &found) {
                let svg = render(&t.template, &theme).unwrap_or_else(|e| panic!("{}: {e}", t.name));
                assert!(svg.starts_with("<svg") && !svg.contains("{{"), "{}", t.name);
                assert!(crate::targets::valid_file(&t.file), "{}", t.file);
            }
        }
    }
    let tonal = render(&targets(Style::Tonal, &found)[1].template, &wallpaper()).unwrap();
    assert!(tonal.contains("#004f53") && tonal.contains("#9cf0f6"));
}

/// The paths are a public contract: the Home Manager module puts
/// `<theming>/share` in XDG_DATA_DIRS, the browser host reads
/// `spectra-browser.svg` there, and each app's package installs its template
/// at `share/icons/spectra-templates/<icon>.svg` (the kit's `installIcon`).
#[test]
fn icon_paths_are_the_public_contract() {
    assert_eq!(TEMPLATES, "icons/spectra-templates");
    let a = data_dir(&[("spectra-music.svg", APP)]);
    let files: Vec<String> = targets(Style::Primary, &discover(&[a.path().into()]))
        .into_iter()
        .map(|t| t.file)
        .collect();
    assert_eq!(
        files,
        [
            "share/icons/hicolor/scalable/apps/spectra-browser.svg",
            "share/icons/hicolor/scalable/apps/spectra-music.svg",
        ]
    );
    assert_eq!(target_name("spectra-music"), "icons:spectra-music");
}

#[test]
fn only_plain_svgs_in_the_icon_folder() {
    assert!(is_file("share/icons/hicolor/scalable/apps/x.svg"));
    for bad in [
        "share/icons/hicolor/scalable/apps/.svg",
        "share/icons/hicolor/scalable/apps/.x.svg",
        "share/icons/hicolor/scalable/apps/a/x.svg",
        "share/icons/hicolor/scalable/apps/../x.svg",
        "share/icons/hicolor/scalable/apps/x.png",
        "share/icons/hicolor/scalable/x.svg",
        "share/icons/hicolor/scalable/appsx.svg",
    ] {
        assert!(!is_file(bad), "{bad}");
        assert!(!crate::targets::valid_file(bad), "{bad}");
    }
}

/// An app's template as its package installs it (every slot once).
const APP: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\"><rect fill=\"{{icon-tile}}\" stroke=\"{{icon-rim}}\"/><path fill=\"{{icon-muted}}\"/><path fill=\"{{icon-ink}}\"/><path fill=\"{{icon-accent}}\"/><path fill=\"{{icon-warm}}\"/></svg>\n";

/// A data dir with these templates in `icons/spectra-templates`.
fn data_dir(files: &[(&str, &str)]) -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    let t = d.path().join(TEMPLATES);
    std::fs::create_dir_all(&t).unwrap();
    for (name, src) in files {
        std::fs::write(t.join(name), src).unwrap();
    }
    d
}

fn names(ts: &[Template]) -> Vec<&str> {
    ts.iter().map(|t| t.icon.as_str()).collect()
}

#[test]
fn every_installed_template_is_found_and_the_first_data_dir_wins() {
    let a = data_dir(&[("spectra-mail.svg", APP), ("spectra-music.svg", APP)]);
    let other = APP.replace("<path", "<circle");
    let b = data_dir(&[
        ("spectra-mail.svg", &other),
        ("spectra-contacts.svg", &other),
    ]);
    let missing = a.path().join("nothing");
    let ts = discover(&[missing, a.path().into(), b.path().into()]);
    assert_eq!(
        names(&ts),
        [
            "spectra-browser",
            "spectra-contacts",
            "spectra-mail",
            "spectra-music"
        ],
        "sorted; the extension's icon built in"
    );
    assert_eq!(ts[2].src, APP, "spectra-mail from the first dir");
    assert_eq!(
        names(&discover(&[])),
        ["spectra-browser"],
        "nothing installed: nothing themed but the browser icon"
    );
}

#[test]
fn an_installed_browser_template_replaces_the_built_in_one() {
    let a = data_dir(&[("spectra-browser.svg", APP)]);
    let ts = discover(&[a.path().into()]);
    assert_eq!(names(&ts), ["spectra-browser"]);
    assert_eq!(ts[0].src, APP);
}

#[test]
fn templates_that_are_not_plain_slotted_svgs_are_skipped() {
    let big = format!("<svg>{}</svg>", " ".repeat(MAX_TEMPLATE));
    let a = data_dir(&[
        ("spectra-ok.svg", APP),
        (".hidden.svg", APP),
        ("spectra-x.png", APP),
        ("spectra-role.svg", "<svg fill=\"{{base0D}}\"/>"),
        ("spectra-slot.svg", "<svg fill=\"{{icon-glow}}\"/>"),
        ("spectra-open.svg", "<svg fill=\"{{icon-ink\"/>"),
        ("spectra-text.svg", "not an svg"),
        ("spectra-big.svg", &big),
    ]);
    std::fs::create_dir(a.path().join(TEMPLATES).join("spectra-dir.svg")).unwrap();
    assert_eq!(
        names(&discover(&[a.path().into()])),
        ["spectra-browser", "spectra-ok"]
    );
}

#[test]
fn data_dirs_follow_the_xdg_base_directories() {
    use std::ffi::OsString;
    let e = |k: &str| -> Option<OsString> {
        match k {
            "HOME" => Some("/h".into()),
            "XDG_DATA_DIRS" => Some("/a/share::relative:/b/share".into()),
            _ => None,
        }
    };
    let dirs: Vec<std::path::PathBuf> = ["/h/.local/share", "/a/share", "/b/share"]
        .iter()
        .map(Into::into)
        .collect();
    assert_eq!(data_dirs(&e), dirs, "empty and relative entries ignored");
    let d = |k: &str| -> Option<OsString> { (k == "XDG_DATA_HOME").then(|| "/d".into()) };
    let dirs: Vec<std::path::PathBuf> = ["/d", "/usr/local/share", "/usr/share"]
        .iter()
        .map(Into::into)
        .collect();
    assert_eq!(data_dirs(&d), dirs, "the spec's defaults");
}
