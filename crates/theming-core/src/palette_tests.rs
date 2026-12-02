use super::*;
use crate::render::render;
use spectra_theme_file::ThemeFile;

fn theme(mode: &str) -> ThemeFile {
    ThemeFile::parse(
        &serde_json::json!({
            "version": 1,
            "scheme": "wallpaper",
            "mode": mode,
            "base16": serde_json::from_str::<serde_json::Value>(
                include_str!("../../../schemes/catppuccin-macchiato.base16.json")
            ).unwrap(),
        })
        .to_string(),
    )
    .unwrap()
}

fn rendered(file: &str, t: &ThemeFile) -> String {
    let target = targets().into_iter().find(|x| x.file == file).unwrap();
    render(&target.template, t).unwrap()
}

#[test]
fn the_yaml_is_a_base16_scheme_with_the_live_colours_and_mode() {
    let t = theme("light");
    let s = spectra_theme_file::scheme_yaml::parse(&rendered("palette.yaml", &t)).unwrap();
    assert_eq!(s.base16, t.base16);
    assert!(!s.dark, "variant follows the mode");
    assert_eq!(s.name.as_deref(), Some("wallpaper"));
}

#[test]
fn the_json_is_versioned_and_has_the_same_colours() {
    let t = theme("dark");
    let v: serde_json::Value = serde_json::from_str(&rendered("palette.json", &t)).unwrap();
    assert_eq!(v["version"], 1);
    assert_eq!(v["variant"], "dark");
    assert_eq!(v["system"], "base16");
    for (k, hex) in &t.base16 {
        assert_eq!(v["palette"][k], hex.as_str(), "{k}");
    }
}

/// Configs outside Home Manager read these paths: a public contract.
#[test]
fn file_names_are_the_public_contract() {
    let files: Vec<(String, String)> = targets().into_iter().map(|t| (t.name, t.file)).collect();
    assert_eq!(
        files,
        [
            ("palette:palette.yaml", "palette.yaml"),
            ("palette:palette.json", "palette.json"),
        ]
        .map(|(n, f)| (n.to_string(), f.to_string()))
        .to_vec(),
        "also update README and 131"
    );
    for t in targets() {
        assert!(crate::targets::valid_file(&t.file));
        assert_eq!(t.kind, Kind::Include, "off removes them");
    }
}

#[test]
fn the_config_turns_it_on_as_both_files_and_takes_no_template() {
    let c: crate::Config = toml::from_str("[targets.palette]\n").unwrap();
    c.validate().unwrap();
    let names: Vec<String> = c.targets().unwrap().into_iter().map(|t| t.name).collect();
    assert_eq!(names, ["palette:palette.yaml", "palette:palette.json"]);
    let c: crate::Config = toml::from_str("[targets.palette]\nfile = \"x.yaml\"\n").unwrap();
    assert!(c.validate().is_err());
}
