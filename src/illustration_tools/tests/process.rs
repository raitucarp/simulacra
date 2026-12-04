//! `illustration-process` end to end on a synthetic tree: singles, idempotence, inbox rules,
//! layer alignment and the QA.

use super::catalog::build_tree;
use super::helpers::{as_jpeg, cream_and_coral, disc_layer, reference_disc, save, subject_on, Scratch, MAGENTA};
use crate::illustration_tools::catalog::cli::write_catalog;
use crate::illustration_tools::catalog::Subjects;
use crate::illustration_tools::imaging::{alpha_iou, magenta_share, opaque_share, open_image};
use crate::illustration_tools::jsonio::{read_json, write_json};
use crate::illustration_tools::paths::join_key;
use crate::illustration_tools::process::cli::execute;
use crate::illustration_tools::process::{find_inbox, inbox_items, ProcessOptions};
use crate::domain::packs::sha256_hex;
use image::DynamicImage;
use serde_json::Value;
use std::collections::HashMap;
use std::path::PathBuf;

pub const PACK: &str = "flat";
const KEYS: [(&str, Option<(u32, u32)>); 7] = [
    ("spot/ideas", Some((160, 120))),
    ("spot/calm", Some((160, 120))),
    ("spot/memory", Some((160, 120))),
    ("spot/reading", Some((160, 120))),
    ("palace/hall", Some((160, 120))),
    ("portrait/face/round", Some((256, 256))),
    ("portrait/face/oval", Some((256, 256))),
];

/// A synthetic tree: assets, catalog, reference renders of the layers, and empty folders.
pub struct Tree {
    pub tmp: Scratch,
    pub options: ProcessOptions,
}

impl Tree {
    pub fn new(name: &str, keys: &[(&str, Option<(u32, u32)>)]) -> Tree {
        let tmp = Scratch::new(name);
        let catalog = build_tree(tmp.path(), keys, &Subjects::default(), &HashMap::new());
        let root = tmp.path().to_path_buf();
        write_catalog(&root.join("catalog.json"), &catalog).expect("catalog");
        let mut options = ProcessOptions::new(PACK);
        options.inbox = Some(root.join("inbox"));
        options.out_root = Some(root.join("packs"));
        options.work = root.join("work");
        options.refs = root.join("refs");
        options.sheets_dir = Some(root.join("sheets"));
        options.catalog = root.join("catalog.json");
        options.assets = root.join("illustrations");
        Tree { tmp, options }
    }

    pub fn dir(&self, name: &str) -> PathBuf {
        self.tmp.path().join(name)
    }

    pub fn drop_image(&self, key: &str, image: &DynamicImage, ext: &str) {
        save(image, &join_key(&self.dir("inbox"), &format!("{key}.{ext}")));
    }

    /// Runs `illustration-process` with `extra` set; true when anything failed.
    pub fn run(&self, edit: impl FnOnce(&mut ProcessOptions)) -> bool {
        let mut options = self.options.clone();
        edit(&mut options);
        execute(&options).expect("processed")
    }

    pub fn manifest(&self) -> Value {
        read_json(&self.dir("packs").join(PACK).join("pack.json")).expect("pack.json").expect("pack.json")
    }

    pub fn state(&self) -> Value {
        read_json(&self.dir("work").join("state").join(format!("{PACK}.json"))).expect("state").expect("state")
    }
}

fn with_layer_refs(tree: &Tree) {
    for key in ["portrait/face/round", "portrait/face/oval"] {
        save(&DynamicImage::ImageRgba8(reference_disc((512, 512), (0.5, 0.45), 0.28)), &join_key(&tree.dir("refs"), &format!("{key}.png")));
    }
}

#[test]
fn a_single_becomes_a_webp_in_pack_json_and_reruns_are_idempotent() {
    let tree = Tree::new("single", &KEYS);
    tree.drop_image("spot/ideas", &DynamicImage::ImageRgb8(subject_on(MAGENTA, (800, 600), true, None)), "png");
    assert!(!tree.run(|o| o.keys = vec!["spot/ideas".into()]));
    let webp = tree.dir("packs").join(PACK).join("spot").join("ideas.webp");
    let entry = tree.manifest()["coverage"]["spot/ideas"].clone();
    let sha = sha256_hex(&std::fs::read(&webp).expect("webp"));
    assert_eq!(entry, serde_json::json!({"file": "spot/ideas.webp", "sha256": sha, "width": 320, "height": 240}));
    let image = open_image(&webp).expect("webp");
    assert_eq!((image.width(), image.height(), image.color().has_alpha()), (320, 240, true));
    let stamp = std::fs::metadata(&webp).and_then(|m| m.modified()).expect("mtime");
    assert!(!tree.run(|o| o.all = true));
    assert_eq!(std::fs::metadata(&webp).and_then(|m| m.modified()).expect("mtime"), stamp, "an unchanged input is skipped");
    assert_eq!(tree.manifest()["name"], "Flat");
    assert!(!tree.run(|o| {
        o.keys = vec!["spot/ideas".into()];
        o.force = true;
    }));
    assert_eq!(tree.manifest()["coverage"]["spot/ideas"]["sha256"], entry["sha256"], "encoding is deterministic");
}

#[test]
fn flow_jpegs_are_read_and_raw_folders_ignored() {
    let tree = Tree::new("jpegs", &KEYS);
    tree.drop_image("spot/calm", &DynamicImage::ImageRgb8(as_jpeg(&cream_and_coral((1024, 1024)), 95)), "jpg");
    save(&DynamicImage::ImageRgb8(as_jpeg(&subject_on(MAGENTA, (800, 600), true, None), 85)), &tree.dir("inbox").join("_raw").join("flow-download-1.jpg"));
    assert_eq!(inbox_items(&tree.dir("inbox")), (vec!["spot/calm".to_string()], vec![]));
    assert_eq!(find_inbox(&tree.dir("inbox"), "spot/calm"), Some(join_key(&tree.dir("inbox"), "spot/calm.jpg")));
    assert!(!tree.run(|o| o.all = true));
    let keyed = open_image(&tree.dir("packs").join(PACK).join("spot").join("calm.webp")).expect("webp").to_rgba8();
    assert_eq!(keyed.dimensions(), (320, 240));
    assert_eq!(magenta_share(&keyed), 0.0);
}

#[test]
fn layers_must_line_up_with_their_reference() {
    let tree = Tree::new("layers", &KEYS);
    with_layer_refs(&tree);
    tree.drop_image("portrait/face/round", &DynamicImage::ImageRgb8(disc_layer((1024, 1024), (0.5, 0.45), 0.28)), "png");
    // Drawn in another place or size, a layer is moved onto its reference; a dot far too small
    // to be the face is another drawing, and fails.
    tree.drop_image("portrait/face/oval", &DynamicImage::ImageRgb8(disc_layer((1024, 1024), (0.7, 0.45), 0.05)), "png");
    assert!(tree.run(|o| o.all = true), "a misaligned layer is a failure");
    let coverage = tree.manifest()["coverage"].clone();
    assert_eq!((coverage["portrait/face/round"]["width"].as_u64(), coverage["portrait/face/round"]["height"].as_u64()), (Some(512), Some(512)));
    assert!(coverage.get("portrait/face/oval").is_none(), "Classic draws the misaligned layer");
    let reasons = tree.state()["items"]["portrait/face/oval"]["reasons"][0].as_str().unwrap_or_default().to_string();
    assert!(reasons.contains("IoU"), "{reasons}");
}

#[test]
fn check_passes_good_files_and_flags_bad_ones() {
    let tree = Tree::new("check", &KEYS);
    tree.drop_image("spot/ideas", &DynamicImage::ImageRgb8(subject_on(MAGENTA, (800, 600), true, None)), "png");
    tree.drop_image("palace/hall", &DynamicImage::ImageRgb8(subject_on(MAGENTA, (800, 600), false, Some((0.0, 0.0, 799.0, 599.0)))), "png");
    assert!(!tree.run(|o| {
        o.all = true;
        o.check = true;
    }));
    let report: Value = read_json(&tree.dir("work").join("qa").join(format!("{PACK}.json"))).expect("qa").expect("qa");
    let statuses: Vec<(&String, &Value)> = report.as_object().expect("report").iter().map(|(k, v)| (k, &v["status"])).collect();
    assert_eq!(statuses.len(), 2);
    assert!(statuses.iter().all(|(_, status)| *status == "pass"), "{report}");
    assert!(tree.dir("work").join(format!("contact-{PACK}-spot.png")).is_file());
    assert!(tree.dir("work").join(format!("contact-{PACK}-palace.png")).is_file());
    let mut bad = image::RgbaImage::new(320, 240);
    for (x, y) in (0..320).flat_map(|x| (0..240).map(move |y| (x, y))) {
        if x <= 40 && y <= 40 {
            bad.put_pixel(x, y, image::Rgba([20, 20, 20, 255]));
        } else if (100..=220).contains(&x) && (60..=180).contains(&y) {
            bad.put_pixel(x, y, image::Rgba([255, 0, 255, 255]));
        }
    }
    let webp = tree.dir("packs").join(PACK).join("spot").join("ideas.webp");
    let bytes = crate::illustration_tools::imaging::encode_webp(&bad).expect("webp");
    std::fs::write(&webp, &bytes).expect("bad file");
    let mut manifest = tree.manifest();
    manifest["coverage"]["spot/ideas"]["sha256"] = Value::String(sha256_hex(&bytes));
    write_json(&tree.dir("packs").join(PACK).join("pack.json"), &manifest).expect("manifest");
    assert!(tree.run(|o| o.check = true));
    let report: Value = read_json(&tree.dir("work").join("qa").join(format!("{PACK}.json"))).expect("qa").expect("qa");
    let reasons = report["spot/ideas"]["reasons"].to_string();
    assert!(reasons.contains("corners") && reasons.contains("magenta"), "{reasons}");
}

#[test]
fn a_solid_finish_gives_way_to_its_classic_overlay() {
    const FINISH: &str = "forms/object/finish/rust";
    let tree = Tree::new("finish", &[(FINISH, Some((256, 256)))]);
    let mut overlay = reference_disc((512, 512), (0.5, 0.5), 0.35);
    overlay.pixels_mut().for_each(|p| p[3] = p[3].min(90));
    save(&DynamicImage::ImageRgba8(overlay), &join_key(&tree.dir("refs"), &format!("{FINISH}.png")));
    tree.drop_image(FINISH, &DynamicImage::ImageRgb8(disc_layer((1024, 1024), (0.5, 0.5), 0.35)), "png");
    assert!(!tree.run(|o| o.all = true), "the finish is kept");
    let stored = open_image(&join_key(&tree.dir("packs").join(PACK), &format!("{FINISH}.webp"))).expect("webp").to_rgba8();
    assert!(opaque_share(&stored) < 0.01, "a solid finish would hide the body; the see-through Classic overlay is stored");
    assert!(alpha_iou(&stored, &reference_disc((512, 512), (0.5, 0.5), 0.35)) > 0.9);
}
