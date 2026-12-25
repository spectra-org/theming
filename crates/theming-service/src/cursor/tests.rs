use std::path::Path;

use spectra_theme_file::ThemeFile;
use spectra_theming_core::targets::valid_file;

use super::*;

const SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32"><path d="M2 2h20v20z" style="fill:#24273a;stroke:#cad3f5"/><path d="M0 0h1v1z" fill="#000" opacity=".2"/></svg>"##;
const SPIN: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32"><circle cx="16" cy="16" r="8" fill="#b7bdf8"/></svg>"##;

/// A tiny theme like catppuccin-cursors: `default` (with `arrow` and,
/// through it, `left_ptr`) and a two-frame `wait`.
pub fn source(at: &Path) {
    let s = at.join(SCALABLE);
    std::fs::create_dir_all(s.join("default")).unwrap();
    std::fs::create_dir_all(s.join("wait")).unwrap();
    std::fs::write(s.join("default/default.svg"), SVG).unwrap();
    std::fs::write(
        s.join("default/metadata.json"),
        r#"[{"filename": "default.svg", "hotspot_x": 2.014, "hotspot_y": 2.0, "nominal_size": 24}]"#,
    )
    .unwrap();
    for f in ["wait-01.svg", "wait-02.svg"] {
        std::fs::write(s.join("wait").join(f), SPIN).unwrap();
    }
    std::fs::write(
        s.join("wait/metadata.json"),
        r#"[{"filename": "wait-01.svg", "hotspot_x": 15.5, "hotspot_y": 15.5, "nominal_size": 24, "delay": 30},
            {"filename": "wait-02.svg", "hotspot_x": 15.5, "hotspot_y": 15.5, "nominal_size": 24, "delay": 30}]"#,
    )
    .unwrap();
    std::os::unix::fs::symlink("default", s.join("arrow")).unwrap();
    std::os::unix::fs::symlink("arrow", s.join("left_ptr")).unwrap();
    std::os::unix::fs::symlink("/etc", s.join("escape")).unwrap();
}

pub fn theme(base00: &str) -> ThemeFile {
    let mut t = ThemeFile::default();
    for i in 0..16 {
        t.base16.insert(format!("base0{i:X}"), "#111111".into());
    }
    t.base16.insert("base00".into(), base00.into());
    t.base16.insert("base05".into(), "#ebdbb2".into());
    t.colours.insert("primary".into(), "#fabd2f".into());
    t
}

#[test]
fn reads_shapes_aliases_and_frames() {
    let d = tempfile::tempdir().unwrap();
    source(d.path());
    let shapes = source::read(d.path()).unwrap();
    let names: Vec<&str> = shapes.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["default", "wait"]);
    assert_eq!(
        shapes[0].aliases,
        ["arrow", "left_ptr"],
        "a link out is no alias"
    );
    assert_eq!(shapes[1].frames.len(), 2);
    assert_eq!(shapes[1].frames[0].delay, Some(30));
    assert!(source::read(&d.path().join("missing")).is_err());
}

#[test]
fn builds_a_slot_in_the_theme_colours() {
    let d = tempfile::tempdir().unwrap();
    source(d.path());
    let b = build_from(d.path(), &theme("#282828"), "b", 24).unwrap();
    let names: Vec<&str> = b.files.iter().map(|(n, _)| n.as_str()).collect();
    for want in [
        "share/icons/spectra-cursor-b/manifest.hl",
        "share/icons/spectra-cursor-b/index.theme",
        "share/icons/spectra-cursor-b/hyprcursors/default.hlc",
        "share/icons/spectra-cursor-b/hyprcursors/wait.hlc",
        "share/icons/spectra-cursor-b/cursors/default",
        "share/icons/spectra-cursor-b/cursors/wait",
        "share/icons/spectra-cursor-b/cursors_scalable/wait/wait-02.svg",
        "share/icons/spectra-cursor-b/cursors_scalable/default/metadata.json",
    ] {
        assert!(names.contains(&want), "{want} in {names:?}");
    }
    for n in names
        .iter()
        .copied()
        .chain(b.links.iter().map(|(n, _)| n.as_str()))
    {
        assert!(valid_file(n), "{n} is a theming file");
    }
    assert!(b.links.contains(&(
        "share/icons/spectra-cursor-b/cursors/left_ptr".into(),
        "default".into()
    )));
    let file = |n: &str| &b.files.iter().find(|(f, _)| f.ends_with(n)).unwrap().1;
    let svg = String::from_utf8(file("default/default.svg").clone()).unwrap();
    assert!(svg.contains("fill:#282828;stroke:#ebdbb2") && svg.contains("#000"));
    assert!(String::from_utf8_lossy(file("wait-01.svg")).contains("#fabd2f"));
    let manifest = String::from_utf8_lossy(file("manifest.hl"));
    assert!(manifest.starts_with("name = spectra-cursor-b\n"));

    // XCursor: 24, 36 and 48 px cursors (32, 48, 64 px images), two frames each for wait.
    let x = file("cursors/wait");
    let u = |i: usize| u32::from_le_bytes(x[i * 4..i * 4 + 4].try_into().unwrap());
    assert_eq!(u(3), 6, "3 sizes × 2 frames");
    let d0 = file("cursors/default");
    let first = u32::from_le_bytes(d0[24..28].try_into().unwrap()) as usize;
    let img =
        |k: usize| u32::from_le_bytes(d0[first + k * 4..first + k * 4 + 4].try_into().unwrap());
    assert_eq!(
        (img(2), img(4), img(6), img(7)),
        (24, 32, 2, 2),
        "nominal, width, hotspot"
    );
    // A pixel inside the body is the theme's background.
    let px = img(9 + 10 * 32 + 14);
    assert_eq!(px, 0xff28_2828);
}

#[test]
fn the_key_follows_colours_and_size_only() {
    let p = Path::new("/src");
    let k = key(p, &theme("#282828"), 24);
    assert_eq!(k, key(p, &theme("#282828"), 24));
    assert_ne!(k, key(p, &theme("#1d2021"), 24));
    assert_ne!(k, key(p, &theme("#282828"), 32));
    let mut other = theme("#282828");
    other.base16.insert("base0C".into(), "#ffffff".into());
    assert_eq!(k, key(p, &other, 24), "a colour no cursor uses");
}

/// `SPECTRA_CURSOR_SOURCE=<theme dir> cargo test -p spectra-theming -- --ignored --nocapture real_source`:
/// the whole catppuccin theme, timed.
#[test]
#[ignore]
fn real_source() {
    let src = std::env::var_os("SPECTRA_CURSOR_SOURCE").expect("SPECTRA_CURSOR_SOURCE");
    let t0 = std::time::Instant::now();
    let shapes = source::read(Path::new(&src)).unwrap();
    let t1 = t0.elapsed();
    let b = build(&shapes, &theme("#282828"), "a", 24).unwrap();
    let bytes: usize = b.files.iter().map(|(_, d)| d.len()).sum();
    println!(
        "{} shapes read in {t1:?}, built in {:?}: {} files, {} links, {} KiB",
        shapes.len(),
        t0.elapsed() - t1,
        b.files.len(),
        b.links.len(),
        bytes / 1024
    );
    if let Some(out) = std::env::var_os("SPECTRA_CURSOR_OUT") {
        let out = Path::new(&out);
        for (f, d) in &b.files {
            let p = out.join(f);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, d).unwrap();
        }
        for (f, to) in &b.links {
            let _ = std::os::unix::fs::symlink(to, out.join(f));
        }
    }
}
