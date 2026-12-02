use super::*;
use crate::render::render;
use spectra_theme_file::ThemeFile;

fn theme(mode: &str, base00: &str) -> ThemeFile {
    let mut base16: serde_json::Value = serde_json::from_str(include_str!(
        "../../../schemes/catppuccin-macchiato.base16.json"
    ))
    .unwrap();
    base16["base00"] = base00.into();
    ThemeFile::parse(
        &serde_json::json!({ "version": 1, "mode": mode, "base16": base16 }).to_string(),
    )
    .unwrap()
}

fn rendered(file: &str, t: &ThemeFile) -> String {
    let target = targets().into_iter().find(|x| x.file == file).unwrap();
    render(&target.template, t).unwrap()
}

#[test]
fn both_files_render_with_the_live_colours() {
    let t = theme("light", "#eff1f5");
    let kv = rendered("kvantum/Spectra.kvconfig", &t);
    let svg = rendered("kvantum/Spectra.svg", &t);
    assert!(kv.starts_with("[%General]\n"), "an INI Kvantum reads");
    assert!(kv.contains("\nbase.color=#eff1f5\n"), "base00 is the base");
    assert!(
        kv.contains("\nhighlight.color=#8aadf4\n"),
        "the highlight is Spectra's primary (base0D)"
    );
    assert!(svg.contains("<svg") && svg.trim_end().ends_with("</svg>"));
    assert!(svg.contains("#eff1f5") && svg.contains("#8aadf4"));
    assert!(!kv.contains("{{") && !svg.contains("{{"));
}

#[test]
fn the_files_are_the_public_contract() {
    let files: Vec<String> = targets().into_iter().map(|t| t.file).collect();
    assert_eq!(files, ["kvantum/Spectra.kvconfig", "kvantum/Spectra.svg"]);
    for t in targets() {
        assert!(crate::targets::valid_file(&t.file), "{}", t.file);
        assert_eq!(t.kind, Kind::Pointer, "your kvantum.kvconfig names it");
        assert!(is_part(&t.name), "{}", t.name);
        assert!(t.file.ends_with(&format!("/{THEME}.kvconfig")) || t.file.ends_with(".svg"));
    }
    assert!(!is_part("kvantum") && !is_part("kvantumx:a"));
}
