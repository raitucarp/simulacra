//! Keys and their Classic templates: layering, tint roles, canvases, stored sizes and fits
//! (the conventions `crate::domain::packs` shares with the app's loader).

use super::paths::join_key;
use super::pystr::round;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Families drawn as stacked 256×256 layers.
const LAYERED_ROOTS: [&str; 2] = ["portrait", "forms"];
/// Groups fitted to the whole canvas although not layered.
const CANVAS_FIT_GROUPS: [&str; 1] = ["palace"];
/// Widest stored image.
const MAX_STORED_WIDTH: u32 = 1024;
/// Stored size of every layer.
const LAYERED_STORED: [u32; 2] = [512, 512];
/// Tags that draw something: a template without any is intentionally empty.
const DRAWABLE: [&str; 8] = ["path", "rect", "circle", "ellipse", "polygon", "polyline", "line", "use"];

/// The group of a key (`empty` for `empty/no_posts`).
pub fn group_of(key: &str) -> &str {
    key.split('/').next().unwrap_or(key)
}

/// Whether `key` belongs to a layered family.
pub fn is_layered(key: &str) -> bool {
    LAYERED_ROOTS.contains(&group_of(key))
}

/// The layer name (`face`, `body`, …) of a layered key.
pub fn layer_of(key: &str) -> Option<&str> {
    let parts: Vec<&str> = key.split('/').collect();
    (is_layered(key) && parts.len() >= 3).then(|| parts[parts.len() - 2])
}

/// Which key colours the runtime recolours in this layer.
pub fn tint_role(key: &str) -> &'static str {
    match (group_of(key), layer_of(key).unwrap_or("")) {
        ("portrait", "face") => "skin",
        ("portrait", "hair" | "brows") => "hair",
        ("forms", "body") => "primary+secondary",
        ("forms", "markings") => "secondary",
        _ => "none",
    }
}

/// Width and height of the first `viewBox` of an SVG, rounded.
pub fn view_box(svg: &str) -> Option<[u32; 2]> {
    let start = svg.find("viewBox=\"")? + "viewBox=\"".len();
    let value = &svg[start..start + svg[start..].find('"')?];
    let numbers: Vec<f64> = value.replace(',', " ").split_whitespace().map(str::parse).collect::<Result<_, _>>().ok()?;
    Some([round(*numbers.get(2)?) as u32, round(*numbers.get(3)?) as u32])
}

/// Whether a template draws nothing (`portrait/accessory/none`).
pub fn is_blank(svg: &str) -> bool {
    !svg.match_indices('<').any(|(at, _)| {
        let rest = &svg[at + 1..];
        DRAWABLE.iter().any(|tag| rest.starts_with(tag) && !rest[tag.len()..].chars().next().is_some_and(|c| c.is_alphanumeric() || c == '_'))
    })
}

/// The stored pixel size: twice the canvas, at most 1024 wide; layers 512×512.
pub fn stored_size(canvas: [u32; 2], layered: bool) -> [u32; 2] {
    if layered {
        return LAYERED_STORED;
    }
    let width = (2 * canvas[0]).min(MAX_STORED_WIDTH);
    [width, round(f64::from(width) * f64::from(canvas[1]) / f64::from(canvas[0])) as u32]
}

/// `W:H` of a canvas in lowest terms.
pub fn aspect_label(canvas: [u32; 2]) -> String {
    let gcd = |mut a: u32, mut b: u32| {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a
    };
    let divisor = gcd(canvas[0], canvas[1]).max(1);
    format!("{}:{}", canvas[0] / divisor, canvas[1] / divisor)
}

/// `canvas` (the whole image, nothing moves) for layers and palace rooms, else `trim`.
pub fn fit_of(key: &str) -> &'static str {
    if is_layered(key) || CANVAS_FIT_GROUPS.contains(&group_of(key)) {
        "canvas"
    } else {
        "trim"
    }
}

/// What processing needs to know of a key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntryInfo {
    pub key: String,
    pub group: String,
    pub canvas: [u32; 2],
    pub stored: [u32; 2],
    pub fit: String,
    pub layered: bool,
    #[serde(default)]
    pub blank: bool,
}

/// Canvas, stored size, fit and layering of a Classic key, read from its SVG under `assets`.
pub fn entry_info(key: &str, assets: &Path) -> Result<EntryInfo, String> {
    let path = join_key(assets, &format!("{key}.svg"));
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let canvas = view_box(&text).ok_or_else(|| format!("{}: no viewBox", path.display()))?;
    let layered = is_layered(key);
    Ok(EntryInfo {
        key: key.to_string(),
        group: group_of(key).to_string(),
        canvas,
        stored: stored_size(canvas, layered),
        fit: fit_of(key).to_string(),
        layered,
        blank: is_blank(&text),
    })
}
