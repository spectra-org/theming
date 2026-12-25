//! XCursor files (libXcursor's format, read by GTK, Qt, X11 apps): every
//! frame rasterised at each size, ARGB32 with premultiplied alpha.

use resvg::{tiny_skia, usvg};

/// One image: a frame at one nominal size.
pub struct Image {
    pub nominal: u32,
    pub width: u32,
    pub height: u32,
    pub hotspot: (u32, u32),
    /// ms.
    pub delay: u32,
    /// ARGB, premultiplied, row by row.
    pub pixels: Vec<u32>,
}

/// libXcursor's still cursors carry 50.
pub const STILL_DELAY: u32 = 50;

/// A parsed SVG (its colours already the theme's). Linked images are
/// never loaded: a cursor reads no other file.
pub fn parse(svg: &str) -> Result<usvg::Tree, String> {
    let resolvers = usvg::Resolvers {
        image_href: usvg::ImageHrefResolver {
            resolve_data: Box::new(|_, _, _, _| None),
            resolve_string: Box::new(|_, _, _| None),
        },
    };
    usvg::Tree::from_str(svg, &usvg::Options::default(), &resolvers).map_err(|e| e.to_string())
}

/// `tree` drawn on a `canvas` px square.
pub fn rasterise(tree: &usvg::Tree, canvas: u32) -> Result<Vec<u32>, String> {
    let mut pm = tiny_skia::Pixmap::new(canvas, canvas).ok_or("an empty canvas")?;
    let size = tree.size();
    let t = tiny_skia::Transform::from_scale(
        canvas as f32 / size.width(),
        canvas as f32 / size.height(),
    );
    resvg::render(tree, t, &mut pm.as_mut());
    // tiny-skia's pixels are premultiplied RGBA, as XCursor wants them (as ARGB).
    Ok(pm
        .pixels()
        .iter()
        .map(|p| {
            u32::from(p.alpha()) << 24
                | u32::from(p.red()) << 16
                | u32::from(p.green()) << 8
                | u32::from(p.blue())
        })
        .collect())
}

const MAGIC: u32 = 0x7275_6358; // "Xcur"
const IMAGE: u32 = 0xfffd_0002;
const HEADER: u32 = 16;
const TOC_ENTRY: u32 = 12;
const IMAGE_HEADER: u32 = 36;

/// The file: images sorted by nominal size, frames in order within one.
pub fn encode(images: &[Image]) -> Vec<u8> {
    let mut order: Vec<&Image> = images.iter().collect();
    order.sort_by_key(|i| i.nominal);
    let mut out = Vec::new();
    let le = |v: &mut Vec<u8>, x: u32| v.extend_from_slice(&x.to_le_bytes());
    for x in [MAGIC, HEADER, 0x1_0000, order.len() as u32] {
        le(&mut out, x);
    }
    let mut at = HEADER + TOC_ENTRY * order.len() as u32;
    for i in &order {
        for x in [IMAGE, i.nominal, at] {
            le(&mut out, x);
        }
        at += IMAGE_HEADER + 4 * i.width * i.height;
    }
    for i in &order {
        let (hx, hy) = (i.hotspot.0.min(i.width - 1), i.hotspot.1.min(i.height - 1));
        for x in [
            IMAGE_HEADER,
            IMAGE,
            i.nominal,
            1,
            i.width,
            i.height,
            hx,
            hy,
            i.delay,
        ] {
            le(&mut out, x);
        }
        for p in &i.pixels {
            le(&mut out, *p);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_square_in_the_theme_colour() {
        let t = parse(r##"<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32"><rect width="16" height="16" fill="#ff0000"/></svg>"##).unwrap();
        let px = rasterise(&t, 64).unwrap();
        assert_eq!(px.len(), 64 * 64);
        assert_eq!(px[0], 0xffff_0000, "opaque red, top left");
        assert_eq!(px[64 * 64 - 1], 0, "clear, bottom right");
    }

    #[test]
    fn layout_like_libxcursor_reads_it() {
        let img = |nominal, w: u32| Image {
            nominal,
            width: w,
            height: w,
            hotspot: (99, 1),
            delay: STILL_DELAY,
            pixels: vec![0; (w * w) as usize],
        };
        let f = encode(&[img(48, 64), img(24, 32)]);
        let u = |i: usize| u32::from_le_bytes(f[i * 4..i * 4 + 4].try_into().unwrap());
        assert_eq!((u(0), u(1), u(2), u(3)), (MAGIC, 16, 0x1_0000, 2));
        // The table, smallest first; the first image right after it.
        assert_eq!((u(4), u(5), u(6)), (IMAGE, 24, 40));
        assert_eq!((u(7), u(8)), (IMAGE, 48));
        let first = 40 / 4;
        assert_eq!(u(first + 4), 32, "width");
        assert_eq!(u(first + 6), 31, "hotspot kept inside");
        assert_eq!(u(9) as usize, 40 + 36 + 32 * 32 * 4);
        assert_eq!(f.len(), 40 + 2 * 36 + 4 * (32 * 32 + 64 * 64));
    }
}
