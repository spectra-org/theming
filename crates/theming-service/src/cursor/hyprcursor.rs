//! hyprcursor's format: a theme folder with `manifest.hl` and one zip per
//! shape (`hyprcursors/<shape>.hlc`) holding `meta.hl` and its SVGs.
//! libhyprcursor reads the zips with libzip; stored entries (no
//! compression) with a fixed date keep the bytes the same for the same input.

use super::source::Shape;

pub fn manifest(name: &str) -> String {
    format!(
        "name = {name}\ndescription = a cursor theme in Spectra's colours\nversion = 1\ncursors_directory = hyprcursors\n"
    )
}

/// `meta.hl` of a shape whose SVGs are `width` user units wide: the
/// hotspot and nominal size as fractions of it, every frame, every alias.
pub fn meta(shape: &Shape, width: f64) -> String {
    let f = &shape.frames[0];
    let mut s = format!(
        "resize_algorithm = none\nhotspot_x = {:.4}\nhotspot_y = {:.4}\nnominal_size = {:.4}\n",
        f.hotspot.0 / width,
        f.hotspot.1 / width,
        f.nominal / width
    );
    for fr in &shape.frames {
        match fr.delay {
            Some(d) if shape.frames.len() > 1 => {
                s += &format!("define_size = 0, {}, {d}\n", fr.file)
            }
            _ => s += &format!("define_size = 0, {}\n", fr.file),
        }
    }
    for a in &shape.aliases {
        s += &format!("define_override = {a}\n");
    }
    s
}

fn crc32(data: &[u8]) -> u32 {
    let mut c = 0xffff_ffffu32;
    for &b in data {
        c ^= u32::from(b);
        for _ in 0..8 {
            c = if c & 1 != 0 {
                (c >> 1) ^ 0xedb8_8320
            } else {
                c >> 1
            };
        }
    }
    !c
}

/// 1980-01-01 00:00 in DOS time: the same bytes at every render.
const DOS_DATE: u16 = (1 << 5) | 1;

/// A zip of stored entries.
pub fn zip(entries: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    let le16 = |v: &mut Vec<u8>, x: u16| v.extend_from_slice(&x.to_le_bytes());
    let le32 = |v: &mut Vec<u8>, x: u32| v.extend_from_slice(&x.to_le_bytes());
    for (name, data) in entries {
        let offset = out.len() as u32;
        let crc = crc32(data);
        let (n, len) = (name.len() as u16, data.len() as u32);
        le32(&mut out, 0x0403_4b50);
        for x in [20, 0, 0, 0, DOS_DATE] {
            le16(&mut out, x);
        }
        for x in [crc, len, len] {
            le32(&mut out, x);
        }
        le16(&mut out, n);
        le16(&mut out, 0);
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(data);

        le32(&mut central, 0x0201_4b50);
        for x in [0x0314, 20, 0, 0, 0, DOS_DATE] {
            le16(&mut central, x);
        }
        for x in [crc, len, len] {
            le32(&mut central, x);
        }
        for x in [n, 0, 0, 0, 0] {
            le16(&mut central, x);
        }
        le32(&mut central, 0o100644 << 16);
        le32(&mut central, offset);
        central.extend_from_slice(name.as_bytes());
    }
    let (at, size, count) = (out.len() as u32, central.len() as u32, entries.len() as u16);
    out.extend_from_slice(&central);
    le32(&mut out, 0x0605_4b50);
    for x in [0, 0, count, count] {
        le16(&mut out, x);
    }
    le32(&mut out, size);
    le32(&mut out, at);
    le16(&mut out, 0);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cursor::source::Frame;

    fn frame(file: &str, delay: Option<u32>) -> Frame {
        Frame {
            file: file.into(),
            svg: String::new(),
            hotspot: (2.014, 2.0),
            nominal: 24.0,
            delay,
        }
    }

    #[test]
    fn meta_like_catppuccin() {
        let s = Shape {
            name: "default".into(),
            aliases: vec!["arrow".into(), "left_ptr".into()],
            frames: vec![frame("default.svg", None)],
        };
        assert_eq!(
            meta(&s, 32.0),
            "resize_algorithm = none\nhotspot_x = 0.0629\nhotspot_y = 0.0625\nnominal_size = 0.7500\ndefine_size = 0, default.svg\ndefine_override = arrow\ndefine_override = left_ptr\n"
        );
        let w = Shape {
            name: "wait".into(),
            aliases: vec![],
            frames: vec![
                frame("wait-01.svg", Some(30)),
                frame("wait-02.svg", Some(30)),
            ],
        };
        assert!(
            meta(&w, 32.0)
                .contains("define_size = 0, wait-01.svg, 30\ndefine_size = 0, wait-02.svg, 30\n")
        );
    }

    #[test]
    fn crc_and_zip_layout() {
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
        let z = zip(&[("meta.hl".into(), b"x = 1\n".to_vec())]);
        assert_eq!(&z[..4], b"PK\x03\x04");
        assert_eq!(&z[z.len() - 22..z.len() - 18], b"PK\x05\x06");
        assert_eq!(
            z,
            zip(&[("meta.hl".into(), b"x = 1\n".to_vec())]),
            "same bytes"
        );
    }
}
