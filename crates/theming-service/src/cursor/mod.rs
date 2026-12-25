//! The cursor target's theme (shell 194): the source's SVG cursors in the
//! theme's colours, as one slot's files: hyprcursor (Hyprland), XCursor
//! (GTK, Qt, X11 apps) and the SVGs (`cursors_scalable`, KDE and newer GTK).
//! Built in memory; `engine/cursor.rs` writes and applies it.

pub mod hyprcursor;
pub mod source;
pub mod xcursor;

use std::path::Path;

use spectra_theme_file::ThemeFile;
use spectra_theming_core::cursor;
use spectra_theming_core::manifest::hash;
use spectra_theming_core::render::render;

use source::{SCALABLE, Shape};

/// Bump when the output changes for the same input: every slot renders again.
const FORMAT: u32 = 1;

/// One slot's files and links (relative to theming's directory; a link's
/// target is a sibling's name).
#[derive(Default)]
pub struct Built {
    pub files: Vec<(String, Vec<u8>)>,
    pub links: Vec<(String, String)>,
}

/// What a render depends on: the same key, the same files.
pub fn key(source: &Path, theme: &ThemeFile, size: u32) -> String {
    let mut s = format!("{FORMAT} {} {size}", source.display());
    for c in cursor::colours() {
        s.push(' ');
        s += &render(&format!("{{{{{c}}}}}"), theme).unwrap_or_default();
    }
    hash(&s)
}

/// The theme for `slot` from the source's shapes.
pub fn build(shapes: &[Shape], theme: &ThemeFile, slot: &str, size: u32) -> Result<Built, String> {
    let dir = cursor::slot_dir(slot);
    let dir = dir.as_str();
    let name = cursor::slot_theme(slot);
    let mut b = Built::default();
    b.files.push((
        format!("{dir}/manifest.hl"),
        hyprcursor::manifest(&name).into_bytes(),
    ));
    b.files.push((
        format!("{dir}/index.theme"),
        format!("[Icon Theme]\nName={name}\nComment=a cursor theme in Spectra's colours\n")
            .into_bytes(),
    ));
    // Shapes are independent: a few threads share the rasterising.
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get().min(4));
    let chunk = shapes.len().div_ceil(threads).max(1);
    let parts: Vec<Result<Built, String>> = std::thread::scope(|s| {
        let handles: Vec<_> = shapes
            .chunks(chunk)
            .map(|c| {
                s.spawn(move || {
                    let mut part = Built::default();
                    for sh in c {
                        shape(&mut part, sh, theme, dir, size)?;
                    }
                    Ok(part)
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| {
                h.join()
                    .unwrap_or_else(|_| Err("a render thread failed".into()))
            })
            .collect()
    });
    for p in parts {
        let p = p?;
        b.files.extend(p.files);
        b.links.extend(p.links);
    }
    Ok(b)
}

fn shape(b: &mut Built, sh: &Shape, theme: &ThemeFile, dir: &str, size: u32) -> Result<(), String> {
    let err = |e: String| format!("{}: {e}", sh.name);
    let mut svgs = Vec::new();
    let mut trees = Vec::new();
    for f in &sh.frames {
        let svg = render(&cursor::template(&f.svg), theme).map_err(|e| err(e.to_string()))?;
        trees.push(xcursor::parse(&svg).map_err(err)?);
        svgs.push(svg);
    }
    let width = f64::from(trees[0].size().width());

    // hyprcursor: one zip per shape, its aliases inside.
    let mut zip = vec![(
        "meta.hl".to_string(),
        hyprcursor::meta(sh, width).into_bytes(),
    )];
    zip.extend(
        sh.frames
            .iter()
            .zip(&svgs)
            .map(|(f, s)| (f.file.clone(), s.clone().into_bytes())),
    );
    b.files.push((
        format!("{dir}/hyprcursors/{}.hlc", sh.name),
        hyprcursor::zip(&zip),
    ));

    // The SVGs as the source has them.
    let meta: Vec<serde_json::Value> = sh
        .frames
        .iter()
        .map(|f| {
            let mut m = serde_json::json!({
                "filename": f.file,
                "hotspot_x": f.hotspot.0,
                "hotspot_y": f.hotspot.1,
                "nominal_size": f.nominal,
            });
            if let Some(d) = f.delay {
                m["delay"] = d.into();
            }
            m
        })
        .collect();
    let at = format!("{dir}/{SCALABLE}/{}", sh.name);
    b.files.push((
        format!("{at}/metadata.json"),
        serde_json::to_vec(&meta).expect("json"),
    ));
    for (f, s) in sh.frames.iter().zip(&svgs) {
        b.files
            .push((format!("{at}/{}", f.file), s.clone().into_bytes()));
    }

    // XCursor: every frame at every size.
    let mut images = Vec::new();
    for n in cursor::xcursor_sizes(size) {
        for (f, t) in sh.frames.iter().zip(&trees) {
            let canvas = (f64::from(n) * width / f.nominal).round().max(1.0) as u32;
            let px = |h: f64| (h * f64::from(canvas) / width).floor().max(0.0) as u32;
            images.push(xcursor::Image {
                nominal: n,
                width: canvas,
                height: canvas,
                hotspot: (px(f.hotspot.0), px(f.hotspot.1)),
                delay: f.delay.unwrap_or(xcursor::STILL_DELAY),
                pixels: xcursor::rasterise(t, canvas).map_err(err)?,
            });
        }
    }
    b.files.push((
        format!("{dir}/cursors/{}", sh.name),
        xcursor::encode(&images),
    ));
    for a in &sh.aliases {
        b.links
            .push((format!("{dir}/cursors/{a}"), sh.name.clone()));
        b.links
            .push((format!("{dir}/{SCALABLE}/{a}"), sh.name.clone()));
    }
    Ok(())
}

/// Reads the source and builds the slot.
pub fn build_from(
    source: &Path,
    theme: &ThemeFile,
    slot: &str,
    size: u32,
) -> Result<Built, String> {
    build(&source::read(source)?, theme, slot, size)
}

#[cfg(test)]
pub(crate) mod tests;
