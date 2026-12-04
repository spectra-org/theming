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
/// colours (the packaged files themselves: each app's icon in its repo).
#[test]
fn primary_with_catppuccin_is_the_packaged_palette() {
    let slots =
        "{{icon-tile}} {{icon-rim}} {{icon-muted}} {{icon-ink}} {{icon-accent}} {{icon-warm}}";
    let out = render(&template(slots, Style::Primary), &catppuccin()).unwrap();
    assert_eq!(out, "#24273a #494d64 #494d64 #8aadf4 #c6a0f6 #eed49f");
}

#[test]
fn every_icon_renders_in_both_styles() {
    for theme in [catppuccin(), wallpaper()] {
        for style in [Style::Primary, Style::Tonal] {
            for t in targets(style) {
                let svg = render(&t.template, &theme).unwrap_or_else(|e| panic!("{}: {e}", t.name));
                assert!(svg.starts_with("<svg") && !svg.contains("{{"), "{}", t.name);
                assert!(crate::targets::valid_file(&t.file), "{}", t.file);
            }
        }
    }
    let tonal = render(&targets(Style::Tonal)[0].template, &wallpaper()).unwrap();
    assert!(tonal.contains("#004f53") && tonal.contains("#9cf0f6"));
}

/// The paths are a public contract: the Home Manager module puts
/// `<theming>/share` in XDG_DATA_DIRS and the browser host reads
/// `spectra-browser.svg` there.
#[test]
fn icon_paths_are_the_public_contract() {
    let files: Vec<String> = targets(Style::Primary)
        .into_iter()
        .map(|t| t.file)
        .collect();
    assert_eq!(
        files,
        [
            "share/icons/hicolor/scalable/apps/spectra-music.svg",
            "share/icons/hicolor/scalable/apps/spectra-home.svg",
            "share/icons/hicolor/scalable/apps/spectra-vault.svg",
            "share/icons/hicolor/scalable/apps/spectra-calendar.svg",
            "share/icons/hicolor/scalable/apps/spectra-files.svg",
            "share/icons/hicolor/scalable/apps/spectra-browser.svg",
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
