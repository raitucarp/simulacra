//! Key labels on contact sheets: 12 px sans-serif text rendered by resvg with the system fonts
//! (no label when the system has none), composited like Pillow's `alpha_composite`.

use image::RgbaImage;
use resvg::usvg::{fontdb, Options, Tree};
use std::sync::{Arc, OnceLock};

const LABEL_SIZE: (u32, u32) = (480, 16);
const LABEL_COLOUR: &str = "#141414";

/// The system fonts, loaded once.
fn fonts() -> Arc<fontdb::Database> {
    static FONTS: OnceLock<Arc<fontdb::Database>> = OnceLock::new();
    FONTS
        .get_or_init(|| {
            let mut db = fontdb::Database::new();
            db.load_system_fonts();
            Arc::new(db)
        })
        .clone()
}

/// `text` with the XML specials escaped.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// The pixels of `text` on a transparent strip.
fn render(text: &str) -> Option<RgbaImage> {
    let (w, h) = LABEL_SIZE;
    let svg = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}"><text x="0" y="12" font-family="sans-serif" font-size="12" fill="{LABEL_COLOUR}">{}</text></svg>"#,
        escape(text)
    );
    let options = Options { fontdb: fonts(), ..Options::default() };
    let tree = Tree::from_str(&svg, &options).ok()?;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(w, h)?;
    resvg::render(&tree, resvg::tiny_skia::Transform::identity(), &mut pixmap.as_mut());
    let pixels = pixmap.pixels().iter().flat_map(|p| {
        let c = p.demultiply();
        [c.red(), c.green(), c.blue(), c.alpha()]
    });
    RgbaImage::from_raw(w, h, pixels.collect())
}

/// `src` composited over `dst` at (`x`, `y`) (Pillow's `alpha_composite`).
fn alpha_composite(dst: &mut RgbaImage, src: &RgbaImage, x: i64, y: i64) {
    for (sx, sy, top) in src.enumerate_pixels() {
        let (dx, dy) = (x + i64::from(sx), y + i64::from(sy));
        if dx < 0 || dy < 0 || dx >= i64::from(dst.width()) || dy >= i64::from(dst.height()) {
            continue;
        }
        let bottom = dst.get_pixel_mut(dx as u32, dy as u32);
        *bottom = image::Rgba(over(top.0, bottom.0));
    }
}

/// One pixel of `top` over `bottom`.
fn over(top: [u8; 4], bottom: [u8; 4]) -> [u8; 4] {
    if top[3] == 0 {
        return bottom;
    }
    let shift = |a: u32| ((a >> 8) + a) >> 8;
    let (src_a, dst_a) = (u32::from(top[3]), u32::from(bottom[3]));
    let blend = dst_a * (255 - src_a);
    let out_a255 = src_a * 255 + blend;
    let coef1 = src_a * 255 * 255 * (1 << 7) / out_a255;
    let coef2 = 255 * (1 << 7) - coef1;
    let mix = |s: u8, d: u8| (shift(u32::from(s) * coef1 + u32::from(d) * coef2 + (0x80 << 7)) >> 7) as u8;
    [mix(top[0], bottom[0]), mix(top[1], bottom[1]), mix(top[2], bottom[2]), shift(out_a255 + 0x80) as u8]
}

/// Draws `text` with its top left at `at`.
pub fn draw_label(sheet: &mut RgbaImage, text: &str, at: (u32, u32)) {
    if let Some(label) = render(text) {
        alpha_composite(sheet, &label, i64::from(at.0), i64::from(at.1));
    }
}
