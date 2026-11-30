//! The embedded files: the site's pages and `meta.json` files, and the screenshots they show
//! (with the site's manifest of their sizes). Release builds embed them; debug builds read them
//! from `docs/`, so an edited page shows on the next launch.

use serde::Deserialize;
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

const PAGE_EXT: &str = ".mdx";
const SHOT_EXT: &str = ".webp";
/// Where the site serves captures from.
const SITE_SHOTS: &str = "/screenshots/";
/// Folder of the light-theme captures, beside the dark ones.
const LIGHT_DIR: &str = "light/";
/// Prefix of a capture's path in the app's asset source.
pub const SHOT_ASSET_ROOT: &str = "docs/screenshots/";

/// Pages and `meta.json` files.
#[derive(rust_embed::RustEmbed)]
#[folder = "docs/content/docs"]
#[include = "**/*.mdx"]
#[include = "*.mdx"]
#[include = "**/meta.json"]
#[include = "meta.json"]
struct PageFiles;

/// Captures of the app (a test keeps unreferenced ones out).
#[derive(rust_embed::RustEmbed)]
#[folder = "docs/public/screenshots"]
#[include = "**/*.webp"]
#[include = "*.webp"]
// Taken by the shot lists, shown on no page.
#[exclude = "*composer-more-menu.webp"]
#[exclude = "*settings-shortcuts.webp"]
#[exclude = "*timeline-busy.webp"]
#[exclude = "*timeline-empty.webp"]
struct ShotFiles;

const SHOT_MANIFEST: &str = include_str!("../../docs/components/screenshots.json");

/// One captured image: its size in pixels, and whether it has a light-theme twin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct ShotInfo {
    pub width: u32,
    pub height: u32,
    #[serde(default)]
    pub light: bool,
}

/// The text of embedded file `path`, with LF line ends.
pub fn text(path: &str) -> Option<String> {
    let data = PageFiles::get(path)?.data;
    Some(String::from_utf8_lossy(&data).replace("\r\n", "\n"))
}

/// Every page file (`guides/shell/index.mdx`).
pub fn page_files() -> Vec<String> {
    PageFiles::iter().filter(|path| path.ends_with(PAGE_EXT)).map(Cow::into_owned).collect()
}

/// Every capture file (`shell-sidebar.webp`, `light/shell-sidebar.webp`).
pub fn shot_files() -> Vec<String> {
    ShotFiles::iter().map(Cow::into_owned).collect()
}

/// Bytes embedded for the docs: pages and captures.
pub fn payload_bytes() -> (usize, usize) {
    let pages = PageFiles::iter().filter_map(|path| PageFiles::get(&path)).map(|file| file.data.len()).sum();
    let shots = ShotFiles::iter().filter_map(|path| ShotFiles::get(&path)).map(|file| file.data.len()).sum();
    (pages, shots)
}

/// The site's manifest of captures.
pub fn shots() -> &'static BTreeMap<String, ShotInfo> {
    static SHOTS: OnceLock<BTreeMap<String, ShotInfo>> = OnceLock::new();
    SHOTS.get_or_init(|| serde_json::from_str(SHOT_MANIFEST).unwrap_or_default())
}

/// The asset path of capture `id` for a dark or light theme (the dark one when it has no
/// light twin), if it is bundled.
pub fn shot_asset(id: &str, dark: bool) -> Option<String> {
    let info = shots().get(id)?;
    let folder = if info.light && !dark { LIGHT_DIR } else { "" };
    let file = format!("{folder}{id}{SHOT_EXT}");
    shot_names().contains(&file).then(|| format!("{SHOT_ASSET_ROOT}{file}"))
}

/// The names of the bundled captures (looking a file up by name reads it in debug builds).
fn shot_names() -> &'static BTreeSet<String> {
    static NAMES: OnceLock<BTreeSet<String>> = OnceLock::new();
    NAMES.get_or_init(|| shot_files().into_iter().collect())
}

/// The id of the capture an image's address on the site names.
pub fn shot_of_src(src: &str) -> Option<&str> {
    let id = src.strip_prefix(SITE_SHOTS)?.trim_start_matches(LIGHT_DIR).strip_suffix(SHOT_EXT)?;
    shots().contains_key(id).then_some(id)
}

/// The bytes of a capture named by its asset path.
pub fn shot_bytes(asset: &str) -> Option<Cow<'static, [u8]>> {
    ShotFiles::get(asset.strip_prefix(SHOT_ASSET_ROOT)?).map(|file| file.data)
}
