//! What is embedded: every capture a page shows, no capture nobody shows, every file accounted
//! for, and a size that stays reasonable.

use crate::docs::bundle::{page_files, payload_bytes, shot_asset, shot_bytes, shot_files, shot_of_src, shots};
use crate::docs::library::library;
use crate::docs::model::{Block, Shot};
use std::collections::BTreeSet;

/// Captures a page shows that are not bundled, with the reason.
const SKIPPED_SHOTS: &[(&str, &str)] = &[
    // The Frames guide: listed in run-frames.json, taken with its next capture run.
    ("frames-page", FRAMES_SHOTS),
    ("frames-empty", FRAMES_SHOTS),
    ("frames-gallery", FRAMES_SHOTS),
    ("frames-gallery-question", FRAMES_SHOTS),
    ("frames-post-menu", FRAMES_SHOTS),
    ("frames-board", FRAMES_SHOTS),
    ("frames-piece-menu", FRAMES_SHOTS),
    ("frames-write-piece", FRAMES_SHOTS),
    ("frames-history", FRAMES_SHOTS),
    ("frames-matrix", FRAMES_SHOTS),
    ("frames-fishbone", FRAMES_SHOTS),
    ("frames-loop", FRAMES_SHOTS),
    ("frames-minto", FRAMES_SHOTS),
    ("frames-canvas", FRAMES_SHOTS),
    // The Publications guide: listed in run-publications.json, taken with its next capture run.
    ("publish-list", PUBLISH_SHOTS),
    ("publish-arrange", PUBLISH_SHOTS),
    ("publish-templates", PUBLISH_SHOTS),
    ("publish-details", PUBLISH_SHOTS),
    ("publish-shelf", PUBLISH_SHOTS),
    ("publish-menu", PUBLISH_SHOTS),
    ("publish-preview", PUBLISH_SHOTS),
    ("publish-post-menu", PUBLISH_SHOTS),
    ("publish-versions", PUBLISH_SHOTS),
    // The Versions guide: listed in run-versions.json, taken with its next capture run.
    ("versions-stream", VERSIONS_SHOTS),
    ("versions-changes", VERSIONS_SHOTS),
    ("versions-post-menu", VERSIONS_SHOTS),
    ("versions-timeline", VERSIONS_SHOTS),
    ("versions-side-by-side", VERSIONS_SHOTS),
    ("versions-badge", VERSIONS_SHOTS),
    ("versions-settings", VERSIONS_SHOTS),
];
const FRAMES_SHOTS: &str = "not captured yet (run-frames.json)";
const PUBLISH_SHOTS: &str = "not captured yet (run-publications.json)";
const VERSIONS_SHOTS: &str = "not captured yet (run-versions.json)";
/// Most bytes of pages and captures embedded together (dark and light captures of a full
/// reshoot come to about 25 MB).
const MAX_PAYLOAD: usize = 30 * 1024 * 1024;
const LIGHT_DIR: &str = "light/";

fn collect<'a>(blocks: &'a [Block], out: &mut Vec<&'a Shot>) {
    for block in blocks {
        match block {
            Block::Screenshot(shot) => out.push(shot),
            Block::ScreenshotGrid { shots, .. } => out.extend(shots),
            other => other.children().into_iter().for_each(|children| collect(children, out)),
        }
    }
}

/// `(page file, capture id)` of every capture on every page.
fn shown() -> Vec<(String, String)> {
    let mut all = Vec::new();
    for meta in library().pages() {
        let page = library().page(&meta.slug).expect("a page");
        let mut shots = Vec::new();
        collect(&page.blocks, &mut shots);
        all.extend(shots.into_iter().map(|shot| (meta.file.clone(), shot.id.clone())));
    }
    all
}

#[test]
fn every_capture_on_a_page_is_bundled_or_skipped_with_a_reason() {
    let shown = shown();
    assert!(shown.len() > 300, "only {} captures found", shown.len());
    let missing: Vec<_> = shown.into_iter().filter(|(_, id)| shot_asset(id, true).is_none() && !SKIPPED_SHOTS.iter().any(|(skipped, _)| skipped == id)).collect();
    assert!(missing.is_empty(), "not bundled: {missing:?}");
}

fn images<'a>(blocks: &'a [Block], out: &mut Vec<&'a str>) {
    for block in blocks {
        if let Block::Image { src, .. } = block {
            out.push(src);
        }
        block.children().into_iter().for_each(|children| images(children, out));
    }
}

#[test]
fn every_image_on_a_page_names_a_bundled_capture() {
    for meta in library().pages() {
        let page = library().page(&meta.slug).expect("a page");
        let mut found = Vec::new();
        images(&page.blocks, &mut found);
        assert!(found.iter().all(|src| shot_of_src(src).is_some()), "{}: {found:?}", meta.file);
    }
    assert_eq!(shot_of_src("/screenshots/shell-sidebar-rail.webp"), Some("shell-sidebar-rail"));
    assert_eq!(shot_of_src("/logo.png"), None);
}

#[test]
fn no_capture_is_bundled_for_nothing() {
    let shown: BTreeSet<String> = shown().into_iter().map(|(_, id)| id).collect();
    let spare: Vec<String> = shot_files().into_iter().filter(|file| !shown.contains(file.trim_start_matches(LIGHT_DIR).trim_end_matches(".webp"))).collect();
    assert!(spare.is_empty(), "no page shows these (exclude them in src/docs/bundle.rs): {spare:?}");
}

#[test]
fn captures_follow_the_theme_and_load_by_their_asset_path() {
    let shown: BTreeSet<String> = shown().into_iter().map(|(_, id)| id).collect();
    for (id, info) in shots().iter().filter(|(id, _)| shown.contains(*id)) {
        let dark = shot_asset(id, true).expect("a dark capture");
        assert!(shot_bytes(&dark).is_some_and(|bytes| !bytes.is_empty()), "{dark}");
        let light = shot_asset(id, false);
        if info.light {
            assert!(light.is_some_and(|path| path.contains(LIGHT_DIR)), "{id} names a light twin that is not bundled");
        } else {
            assert_eq!(light, Some(dark), "{id} has one capture for both themes");
        }
    }
    assert_eq!(shot_asset("no-such-capture", true), None);
    assert!(shot_bytes("illustrations/spot/reading.svg").is_none());
}

#[test]
fn the_embedded_payload_stays_reasonable() {
    let (pages, shots) = payload_bytes();
    println!("docs payload: {} KB of pages, {} KB of captures in {} files", pages / 1024, shots / 1024, shot_files().len());
    assert!(pages + shots <= MAX_PAYLOAD, "{} bytes", pages + shots);
}

/// The site is built from the same files: every `.mdx` under `docs/content/docs` is bundled.
#[test]
fn every_page_of_the_site_is_bundled() {
    fn walk(dir: &std::path::Path, out: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).expect("a folder").flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().is_some_and(|ext| ext == "mdx") {
                out.push(path.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    let mut files = Vec::new();
    walk(std::path::Path::new("docs/content/docs"), &mut files);
    let site: BTreeSet<String> = files.iter().filter_map(|path| path.strip_prefix("docs/content/docs/")).map(str::to_string).collect();
    assert_eq!(page_files().into_iter().collect::<BTreeSet<_>>(), site);
}
