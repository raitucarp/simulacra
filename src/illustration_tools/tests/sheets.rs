//! Sheets: layout, prompts, composing, and slicing generated sheets (a smaller download, a
//! 1024 JPEG of a 2048 sheet, empty and edge-touching cells).

use super::helpers::{as_jpeg, css, ellipse, save, scene, Scratch, CORAL, CREAM, MAGENTA};
use super::process::{Tree, PACK};
use crate::illustration_tools::catalog::{Catalog, Entry};
use crate::illustration_tools::imaging::resample::{resize_rgba, Filter};
use crate::illustration_tools::imaging::{corners_clear, magenta_share, open_image};
use crate::illustration_tools::paths::join_key;
use crate::illustration_tools::sheets::{grid_of, layout, sheet_batches, write_sheet, SheetLayout, GUTTER_SHARE, SIZES};
use image::{DynamicImage, RgbImage, RgbaImage};
use std::collections::BTreeMap;

/// Solid reference renders for `keys`.
fn solid_refs(tree: &Tree, keys: &[&str], colour: [u8; 4]) {
    for key in keys {
        save(&DynamicImage::ImageRgba8(RgbaImage::from_pixel(320, 240, image::Rgba(colour))), &join_key(&tree.dir("refs"), &format!("{key}.png")));
    }
}

/// What Flow might return for the spot sheet: a subject of two parts in cell 1, one crossing
/// into the gutter in cell 2, none in cell 3 and one plain subject in cell 4.
fn fake_generation(layout: &SheetLayout) -> RgbImage {
    let mut body = String::new();
    for (index, cell) in layout.cells.iter().enumerate() {
        let [x, y, w, h] = cell.bbox.map(|v| v as f64);
        let at = |fx0: f64, fy0: f64, fx1: f64, fy1: f64| (x + w * fx0, y + h * fy0, x + w * fx1, y + h * fy1);
        match index {
            0 => {
                body += &ellipse(at(0.1, 0.2, 0.7, 0.8), &css([30, 140, 220]));
                body += &ellipse(at(0.78, 0.1, 0.9, 0.26), &css([250, 200, 40]));
            }
            1 => body += &ellipse((x + w * 0.3, y + h * 0.3, x + w + layout.gutter as f64, y + h * 0.7), &css([240, 240, 240])),
            2 => {}
            _ => body += &ellipse(at(0.2, 0.15, 0.8, 0.85), &css([30, 140, 220])),
        }
    }
    scene((layout.size[0], layout.size[1]), MAGENTA, &body)
}

#[test]
fn a_sheet_round_trips_and_bad_cells_are_flagged() {
    let keys = [("spot/ideas", Some((160, 120))), ("spot/calm", Some((160, 120))), ("spot/memory", Some((160, 120))), ("spot/reading", Some((160, 120))), ("portrait/face/round", Some((256, 256))), ("portrait/face/oval", Some((256, 256)))];
    let tree = Tree::new("sheet", &keys);
    let catalog = Catalog::load(&tree.dir("catalog.json")).expect("catalog");
    let batches = sheet_batches(&catalog, None, &[]);
    assert_eq!(batches.iter().map(|(id, _)| id.as_str()).collect::<Vec<_>>(), ["spot-01", "layer-portrait-face-01"]);
    let spot = &batches[0].1;
    assert_eq!(spot.len(), 4);
    solid_refs(&tree, &["spot/ideas", "spot/calm", "spot/memory", "spot/reading"], [10, 120, 200, 255]);
    let layout = write_sheet(PACK, "spot-01", spot, &catalog.templates, &tree.dir("sheets"), &tree.dir("refs"), false).expect("sheet");
    assert!(tree.dir("sheets").join("spot-01.png").is_file());
    let text = std::fs::read_to_string(tree.dir("sheets").join("spot-01.txt")).expect("prompt");
    assert!(text.contains("Row 1, cell 1:") && text.contains("Row 2, cell 2:"), "{text}");
    let generated = DynamicImage::ImageRgb8(fake_generation(&layout)).to_rgba8();
    let half = resize_rgba(&generated, generated.width() / 2, generated.height() / 2, Filter::Lanczos);
    save(&DynamicImage::ImageRgba8(half), &tree.dir("inbox").join("spot-01.png")); // a smaller download: boxes are scaled
    assert!(tree.run(|o| o.sheets = vec!["spot-01".into()]));
    let coverage = tree.manifest()["coverage"].clone();
    let cell_keys: Vec<&str> = layout.cells.iter().map(|c| c.key.as_str()).collect();
    assert!(coverage.get(cell_keys[0]).is_some(), "a subject of two parts");
    assert!(coverage.get(cell_keys[3]).is_some());
    assert!(coverage.get(cell_keys[1]).is_none(), "a part crossing into the gutter");
    assert!(coverage.get(cell_keys[2]).is_none(), "an empty cell");
    let state = tree.state();
    assert!(state["items"][cell_keys[1]]["reasons"][0].as_str().unwrap_or_default().contains("touches the cell edge"));
    assert!(state["items"][cell_keys[2]]["reasons"][0].as_str().unwrap_or_default().contains("empty"));
}

#[test]
fn a_1024_jpeg_of_a_2048_sheet_slices_cleanly() {
    let names: Vec<String> = (0..9).map(|i| format!("mbti/type{i}")).collect();
    let keys: Vec<(&str, Option<(u32, u32)>)> = names.iter().map(|k| (k.as_str(), Some((160, 120)))).collect();
    let tree = Tree::new("flowsheet", &keys);
    let catalog = Catalog::load(&tree.dir("catalog.json")).expect("catalog");
    let batches = sheet_batches(&catalog, None, &[]);
    assert_eq!(batches.iter().map(|(id, _)| id.as_str()).collect::<Vec<_>>(), ["trait-mbti-01"]);
    solid_refs(&tree, &names.iter().map(String::as_str).collect::<Vec<_>>(), [40, 160, 120, 255]);
    let layout = write_sheet(PACK, "trait-mbti-01", &batches[0].1, &catalog.templates, &tree.dir("sheets"), &tree.dir("refs"), false).expect("sheet");
    assert_eq!(layout.size.iter().max(), Some(&2048));
    assert!(SIZES.iter().any(|(label, _, _)| *label == layout.aspect));
    let mut body = String::new();
    for cell in &layout.cells {
        let [x, y, w, h] = cell.bbox.map(|v| v as f64);
        body += &ellipse((x + w * 0.2, y + h * 0.15, x + w * 0.8, y + h * 0.85), &css(CREAM));
        body += &format!(r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}"/>"#, x + w * 0.4, y + h * 0.4, w * 0.2, h * 0.2, css(CORAL));
    }
    let generated = DynamicImage::ImageRgb8(scene((layout.size[0], layout.size[1]), MAGENTA, &body)).to_rgba8();
    let scale = 1024.0 / f64::from(generated.width().max(generated.height()));
    let (w, h) = ((f64::from(generated.width()) * scale).round() as u32, (f64::from(generated.height()) * scale).round() as u32);
    let small = DynamicImage::ImageRgba8(resize_rgba(&generated, w, h, Filter::Lanczos)).to_rgb8();
    save(&DynamicImage::ImageRgb8(as_jpeg(&small, 95)), &tree.dir("inbox").join("trait-mbti-01.jpg"));
    assert!(!tree.run(|o| o.sheets = vec!["trait-mbti-01".into()]));
    let coverage = tree.manifest()["coverage"].as_object().cloned().unwrap_or_default();
    let mut covered: Vec<&String> = coverage.keys().collect();
    covered.sort();
    let mut expected: Vec<&String> = layout.cells.iter().map(|c| &c.key).collect();
    expected.sort();
    assert_eq!(covered, expected);
    for (key, entry) in &coverage {
        assert_eq!((entry["width"].as_u64(), entry["height"].as_u64()), (Some(320), Some(240)), "{key}");
        let keyed = open_image(&tree.dir("packs").join(PACK).join(entry["file"].as_str().unwrap_or_default())).expect("webp").to_rgba8();
        assert_eq!(magenta_share(&keyed), 0.0, "{key}");
        assert!(corners_clear(&keyed), "{key}");
    }
}

#[test]
fn cells_fit_with_gutters_and_a_flow_aspect() {
    let labels: Vec<&str> = SIZES.iter().map(|s| s.0).collect();
    assert_eq!(labels, ["1:1", "16:9", "9:16", "4:3", "3:4"], "Flow's only aspects");
    for (label, width, height) in SIZES {
        let (a, b) = label.split_once(':').map(|(a, b)| (a.parse::<f64>().unwrap_or(0.0), b.parse::<f64>().unwrap_or(1.0))).unwrap_or_default();
        assert!((f64::from(width) / f64::from(height) - a / b).abs() < 0.01);
    }
    for (count, batch, canvas) in [(9, "sheet3x3", [160, 120]), (4, "sheet2x2", [320, 120]), (4, "sheet2x2", [200, 240]), (5, "sheet3x3", [64, 64]), (9, "sheet3x3", [256, 256])] {
        let plan = layout(count, batch, canvas);
        let [width, height] = plan.size.map(i64::from);
        assert!(labels.contains(&plan.aspect.as_str()) && width.max(height) <= 2048);
        for cell in &plan.cells {
            let [x, y, w, h] = cell.bbox;
            assert!(0 < x && 0 < y && x + w < width && y + h < height, "{count} {batch} {cell:?}");
            assert!((w as f64 / h as f64 - f64::from(canvas[0]) / f64::from(canvas[1])).abs() < 0.02);
            assert!(plan.gutter as f64 >= GUTTER_SHARE * w as f64 - 1.0);
        }
    }
    assert_eq!(layout(4, "sheet2x2", [320, 120]).aspect, "16:9");
    assert_eq!(layout(5, "sheet3x3", [64, 64]).grid, [2, 3]);
    assert_eq!((grid_of(4, 3), grid_of(5, 3), grid_of(3, 3)), ((2, 2), (2, 3), (1, 3)));
}

#[test]
fn missing_refs_are_named() {
    let tmp = Scratch::new("refs");
    let entry = |key: &str| Entry {
        key: key.into(),
        group: "spot".into(),
        order: 0,
        source: String::new(),
        canvas: [160, 120],
        aspect: "4:3".into(),
        stored: [320, 240],
        fit: "trim".into(),
        layered: false,
        role: "none".into(),
        generate: true,
        batch: "sheet2x2".into(),
        sheet: Some("spot-01".into()),
        subject: key.into(),
        context: None,
        cell: key.into(),
        constraints: Vec::new(),
        prompts: BTreeMap::new(),
    };
    let entries = [entry("spot/x"), entry("spot/y")];
    let err = write_sheet(PACK, "spot-01", &entries, &BTreeMap::new(), tmp.path(), &tmp.path().join("none"), false).expect_err("missing refs");
    assert!(err.contains("spot/x"), "{err}");
    write_sheet(PACK, "spot-01", &entries, &BTreeMap::new(), tmp.path(), &tmp.path().join("none"), true).expect("placeholder sheet");
    assert!(tmp.path().join("spot-01.png").is_file());
}
