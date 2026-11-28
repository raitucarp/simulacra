//! Key labels on contact sheets: 12 px sans-serif text rendered by resvg with the system fonts
//! (no label when the system has none).

use crate::illustration_tools::imaging::pixels::alpha_composite;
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

/// Draws `text` with its top left at `at`.
pub fn draw_label(sheet: &mut RgbaImage, text: &str, at: (u32, u32)) {
    if let Some(label) = render(text) {
        alpha_composite(sheet, &label, i64::from(at.0), i64::from(at.1));
    }
}
