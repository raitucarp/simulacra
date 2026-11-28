//! Shared fixtures of the tooling tests: synthetic Flow-like images (drawn as SVG and rendered
//! anti-aliased by resvg), a 4:2:0 JPEG round trip, scratch folders and tiny asset trees.

use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, RgbImage, RgbaImage};
use std::path::{Path, PathBuf};

pub const MAGENTA: [u8; 3] = [255, 0, 255];
pub const OFF_MAGENTA: [u8; 3] = [236, 18, 229];
pub const CREAM: [u8; 3] = [250, 240, 215];
pub const CORAL: [u8; 3] = [255, 127, 80];

/// A scratch folder, removed when dropped.
pub struct Scratch(pub PathBuf);

impl Scratch {
    pub fn new(name: &str) -> Scratch {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let path = std::env::temp_dir().join(format!("simulacra-illus-{name}-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("scratch folder");
        Scratch(path)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// `rgb(r,g,b)` of a colour.
pub fn css([r, g, b]: [u8; 3]) -> String {
    format!("rgb({r},{g},{b})")
}

/// The RGBA pixels of an SVG document.
pub fn render_svg(svg: &str) -> RgbaImage {
    let tree = resvg::usvg::Tree::from_str(svg, &resvg::usvg::Options::default()).expect("test svg");
    let size = tree.size();
    let mut pixmap = resvg::tiny_skia::Pixmap::new(size.width() as u32, size.height() as u32).expect("pixmap");
    resvg::render(&tree, resvg::tiny_skia::Transform::identity(), &mut pixmap.as_mut());
    let pixels = pixmap.pixels().iter().flat_map(|p| {
        let c = p.demultiply();
        [c.red(), c.green(), c.blue(), c.alpha()]
    });
    RgbaImage::from_raw(size.width() as u32, size.height() as u32, pixels.collect()).expect("pixels")
}

/// An SVG of `size` on a solid `background` holding `body`.
pub fn scene((w, h): (u32, u32), background: [u8; 3], body: &str) -> RgbImage {
    let svg = format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}"><rect width="{w}" height="{h}" fill="{}"/>{body}</svg>"#, css(background));
    DynamicImage::ImageRgba8(render_svg(&svg)).to_rgb8()
}

/// An ellipse filling the box `(x0, y0, x1, y1)`.
pub fn ellipse((x0, y0, x1, y1): (f64, f64, f64, f64), fill: &str) -> String {
    format!(r#"<ellipse cx="{}" cy="{}" rx="{}" ry="{}" fill="{fill}"/>"#, (x0 + x1) / 2.0, (y0 + y1) / 2.0, (x1 - x0) / 2.0, (y1 - y0) / 2.0)
}

/// A white disc with a blue panel and a purple dot (anti-aliased) on `background`, with an
/// optional soft drop shadow cast onto the background, like a careless generation.
pub fn subject_on(background: [u8; 3], (w, h): (u32, u32), shadow: bool, area: Option<(f64, f64, f64, f64)>) -> RgbImage {
    let (wf, hf) = (f64::from(w), f64::from(h));
    let (x0, y0, x1, y1) = area.unwrap_or(((wf * 0.3).trunc(), (hf * 0.18).trunc(), (wf * 0.7).trunc(), (hf * 0.72).trunc()));
    let mut body = String::new();
    if shadow {
        body += r#"<filter id="s" x="-50%" y="-50%" width="200%" height="200%"><feGaussianBlur stdDeviation="12"/></filter>"#;
        body += &ellipse((x0 + 10.0, y1 - 10.0, x1 - 10.0, y1 + (hf * 0.1).trunc()), r#"black" fill-opacity="0.431" filter="url(#s)"#);
    }
    let (cx, cy, rw, rh) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0, (x1 - x0) / 4.0, (y1 - y0) / 4.0);
    body += &ellipse((x0, y0, x1, y1), &css([250, 250, 250]));
    body += &format!(r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}"/>"#, cx - rw, cy - rh, 2.0 * rw, 2.0 * rh, css([60, 120, 220]));
    body += &ellipse((cx - rw / 2.0, cy - rh / 2.0, cx + rw / 2.0, cy + rh / 2.0), &css([140, 60, 190]));
    scene((w, h), background, &body)
}

/// A cream disc, an overlapping coral card and a thin cream line, anti-aliased, on magenta:
/// the colours that showed a pink fringe in the first Flow tests.
pub fn cream_and_coral((w, h): (u32, u32)) -> RgbImage {
    let (wf, hf) = (f64::from(w), f64::from(h));
    let mut body = ellipse((wf * 0.2, hf * 0.2, wf * 0.65, hf * 0.72), &css(CREAM));
    body += &format!(r#"<rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="{}"/>"#, wf * 0.5, hf * 0.4, wf * 0.32, hf * 0.4, wf * 0.08, css(CORAL));
    body += &format!(r#"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="{}" stroke-width="{}"/>"#, wf * 0.15, hf * 0.85, wf * 0.85, hf * 0.87, css(CREAM), wf * 0.012);
    scene((w, h), MAGENTA, &body)
}

/// Full-resolution chroma of a 2×2-subsampled plane (libjpeg's "fancy" triangle upsampling).
fn upsample(half: &[f32], (hw, hh): (usize, usize), (w, h): (usize, usize)) -> Vec<f32> {
    let at = |x: i64, y: i64| half[(y.clamp(0, hh as i64 - 1) as usize) * hw + x.clamp(0, hw as i64 - 1) as usize];
    let mut out = vec![0.0; w * h];
    for y in 0..h {
        for x in 0..w {
            let (fx, fy) = ((x as f32 - 0.5) / 2.0, (y as f32 - 0.5) / 2.0);
            let (ix, iy) = (fx.floor() as i64, fy.floor() as i64);
            let (tx, ty) = (fx - fx.floor(), fy - fy.floor());
            let top = at(ix, iy) * (1.0 - tx) + at(ix + 1, iy) * tx;
            let bottom = at(ix, iy + 1) * (1.0 - tx) + at(ix + 1, iy + 1) * tx;
            out[y * w + x] = top * (1.0 - ty) + bottom * ty;
        }
    }
    out
}

/// `image` after a round trip through a 4:2:0 JPEG (what Flow serves): chroma averaged over
/// 2×2 blocks and upsampled again, then JPEG-compressed at `quality`.
pub fn as_jpeg(image: &RgbImage, quality: u8) -> RgbImage {
    let (w, h) = (image.width() as usize, image.height() as usize);
    let ycc: Vec<[f32; 3]> = image.pixels().map(|p| {
        let [r, g, b] = p.0.map(f32::from);
        [0.299 * r + 0.587 * g + 0.114 * b, 128.0 - 0.168_736 * r - 0.331_264 * g + 0.5 * b, 128.0 + 0.5 * r - 0.418_688 * g - 0.081_312 * b]
    }).collect();
    let (hw, hh) = (w.div_ceil(2), h.div_ceil(2));
    let half = |c: usize| (0..hw * hh).map(|i| {
        let (bx, by) = (i % hw * 2, i / hw * 2);
        let cells: Vec<f32> = [(0, 0), (1, 0), (0, 1), (1, 1)].iter().map(|(dx, dy)| ycc[(by + dy).min(h - 1) * w + (bx + dx).min(w - 1)][c]).collect();
        cells.iter().sum::<f32>() / 4.0
    }).collect::<Vec<f32>>();
    let (cb, cr) = (upsample(&half(1), (hw, hh), (w, h)), upsample(&half(2), (hw, hh), (w, h)));
    let mixed = RgbImage::from_fn(w as u32, h as u32, |x, y| {
        let i = y as usize * w + x as usize;
        let (luma, b, r) = (ycc[i][0], cb[i] - 128.0, cr[i] - 128.0);
        let level = |v: f32| v.round().clamp(0.0, 255.0) as u8;
        image::Rgb([level(luma + 1.402 * r), level(luma - 0.344_136 * b - 0.714_136 * r), level(luma + 1.772 * b)])
    });
    let mut bytes = Vec::new();
    JpegEncoder::new_with_quality(&mut bytes, quality).encode_image(&mixed).expect("jpeg");
    image::load_from_memory(&bytes).expect("decoded jpeg").to_rgb8()
}

/// A shaded grey (#808080 key colour) disc on magenta, like a generated face layer.
pub fn disc_layer((w, h): (u32, u32), centre: (f64, f64), radius: f64) -> RgbImage {
    let (cx, cy, r) = (centre.0 * f64::from(w), centre.1 * f64::from(h), radius * f64::from(w.min(h)));
    let mut body = ellipse((cx - r, cy - r, cx + r, cy + r), &css([128, 128, 128]));
    body += &ellipse((cx - r * 0.7, cy - r * 0.8, cx + r * 0.1, cy - r * 0.1), &css([160, 160, 160]));
    body += &ellipse((cx - r * 0.2, cy + r * 0.3, cx + r * 0.8, cy + r * 0.85), &css([100, 100, 100]));
    scene((w, h), MAGENTA, &body)
}

/// A transparent reference render whose alpha is the disc of [`disc_layer`].
pub fn reference_disc((w, h): (u32, u32), centre: (f64, f64), radius: f64) -> RgbaImage {
    let (cx, cy, r) = (centre.0 * f64::from(w), centre.1 * f64::from(h), radius * f64::from(w.min(h)));
    let body = ellipse((cx - r, cy - r, cx + r, cy + r), &css([128, 128, 128]));
    render_svg(&format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}">{body}</svg>"#))
}

/// Writes `<root>/illustrations/<key>.svg` for `(key, canvas)` (`None` = a blank layer).
pub fn asset_tree(root: &Path, keys: &[(&str, Option<(u32, u32)>)]) -> PathBuf {
    let assets = root.join("illustrations");
    for (key, size) in keys {
        let path = crate::illustration_tools::paths::join_key(&assets, &format!("{key}.svg"));
        std::fs::create_dir_all(path.parent().expect("folder")).expect("asset folder");
        let svg = match size {
            Some((w, h)) => format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" fill="none"><rect x="4" y="4" width="10" height="10" fill="{{{{accent}}}}"/></svg>"#),
            None => r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" fill="none"></svg>"#.to_string(),
        };
        std::fs::write(path, svg).expect("asset svg");
    }
    assets
}

/// Saves an image (format from the extension), creating its folder.
pub fn save(image: &DynamicImage, path: &Path) {
    std::fs::create_dir_all(path.parent().expect("folder")).expect("folder");
    image.save(path).expect("saved image");
}
