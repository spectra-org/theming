//! Reading a source cursor theme: its SVG cursors in `cursors_scalable/`
//! (KDE's layout, which catppuccin-cursors ships): one folder per shape with
//! `metadata.json` and its frames, and links for the other names of a shape.

use std::path::Path;

use serde_json::Value;

pub const SCALABLE: &str = "cursors_scalable";
/// Bounds that keep a broken or hostile source small.
const MAX_SHAPES: usize = 512;
const MAX_FRAMES: usize = 64;
const MAX_SVG: u64 = 1024 * 1024;

#[derive(Clone, Debug, PartialEq)]
pub struct Shape {
    pub name: String,
    /// The shape's other names (the links to its folder), sorted.
    pub aliases: Vec<String>,
    pub frames: Vec<Frame>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub file: String,
    pub svg: String,
    /// In the SVG's user units, as metadata.json gives them.
    pub hotspot: (f64, f64),
    /// The size the cursor is meant to have at the SVG's width (24 of 32).
    pub nominal: f64,
    /// ms; `None` for a still cursor.
    pub delay: Option<u32>,
}

struct Meta {
    filename: String,
    hotspot_x: f64,
    hotspot_y: f64,
    nominal_size: f64,
    delay: Option<u32>,
}

impl Meta {
    fn from(v: &Value) -> Option<Meta> {
        let n = |k: &str| v.get(k)?.as_f64();
        Some(Meta {
            filename: v.get("filename")?.as_str()?.to_string(),
            hotspot_x: n("hotspot_x")?,
            hotspot_y: n("hotspot_y")?,
            nominal_size: n("nominal_size")?,
            delay: v
                .get("delay")
                .and_then(Value::as_u64)
                .map(|d| d.min(10_000) as u32),
        })
    }
}

/// A plain file or folder name.
pub fn plain(n: &str) -> bool {
    !n.is_empty()
        && !n.starts_with('.')
        && n.len() <= 128
        && n.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '+'))
}

/// The shapes of the theme at `dir`, sorted by name.
pub fn read(dir: &Path) -> Result<Vec<Shape>, String> {
    let root = dir.join(SCALABLE);
    let entries = std::fs::read_dir(&root).map_err(|e| format!("{}: {e}", root.display()))?;
    let mut shapes = Vec::new();
    let mut links = Vec::new();
    for e in entries.flatten() {
        let Some(name) = e.file_name().to_str().map(str::to_string) else {
            continue;
        };
        if !plain(&name) {
            continue;
        }
        let ft = e.file_type().map_err(|e| e.to_string())?;
        if let Ok(to) = std::fs::read_link(e.path()) {
            // Another name of a shape: a link to a sibling folder.
            if let Some(to) = to.to_str()
                && plain(to)
            {
                links.push((name, to.to_string()));
            }
        } else if ft.is_dir() {
            shapes.push(read_shape(&e.path(), name)?);
        }
        if shapes.len() > MAX_SHAPES {
            return Err(format!("{}: more than {MAX_SHAPES} shapes", root.display()));
        }
    }
    if shapes.is_empty() {
        return Err(format!("{}: no cursors", root.display()));
    }
    shapes.sort_by(|a, b| a.name.cmp(&b.name));
    // A link to a link counts for the shape at its end.
    for (alias, to) in &links {
        let mut at = to.as_str();
        for _ in 0..8 {
            match links.iter().find(|(n, _)| n == at) {
                Some((_, next)) => at = next,
                None => break,
            }
        }
        if let Some(s) = shapes.iter_mut().find(|s| s.name == at) {
            s.aliases.push(alias.clone());
        }
    }
    for s in &mut shapes {
        s.aliases.sort();
    }
    Ok(shapes)
}

fn read_shape(dir: &Path, name: String) -> Result<Shape, String> {
    let at = |e: &dyn std::fmt::Display| format!("{}: {e}", dir.display());
    let text = std::fs::read_to_string(dir.join("metadata.json")).map_err(|e| at(&e))?;
    let list: Vec<Value> = serde_json::from_str(&text).map_err(|e| at(&e))?;
    let metas: Vec<Meta> = list
        .iter()
        .map(Meta::from)
        .collect::<Option<_>>()
        .ok_or_else(|| at(&"a frame without filename, hotspot or nominal_size"))?;
    if metas.is_empty() || metas.len() > MAX_FRAMES {
        return Err(at(&"1 to 64 frames"));
    }
    let mut frames = Vec::new();
    for m in metas {
        if !plain(&m.filename) || !m.filename.ends_with(".svg") {
            return Err(at(&format!("{:?} is not an SVG name", m.filename)));
        }
        let p = dir.join(&m.filename);
        let meta = std::fs::symlink_metadata(&p).map_err(|e| at(&e))?;
        if !meta.is_file() || meta.len() > MAX_SVG {
            return Err(at(&format!("{} is not a small file", m.filename)));
        }
        let ok = |v: f64| v.is_finite() && (0.0..=4096.0).contains(&v);
        if !ok(m.hotspot_x) || !ok(m.hotspot_y) || !ok(m.nominal_size) || m.nominal_size < 1.0 {
            return Err(at(&"hotspot or nominal_size out of range"));
        }
        frames.push(Frame {
            svg: std::fs::read_to_string(&p).map_err(|e| at(&e))?,
            file: m.filename,
            hotspot: (m.hotspot_x, m.hotspot_y),
            nominal: m.nominal_size,
            delay: m.delay.map(|d| d.max(1)),
        });
    }
    Ok(Shape {
        name,
        aliases: Vec::new(),
        frames,
    })
}
