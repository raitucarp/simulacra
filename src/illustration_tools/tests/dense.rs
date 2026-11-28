//! Dense and ad-hoc sheets: `--grid N`, `--size 4096` and `--compose ID --keys …`, sliced by
//! `illustration-process` like catalog sheets.

use super::helpers::{css, ellipse, save, scene, MAGENTA};
use super::process::{Tree, PACK};
use crate::illustration_tools::catalog::Catalog;
use crate::illustration_tools::sheets::cli::compose_entries;
use crate::illustration_tools::sheets::{layout, layout_shaped, write_sheet_shaped, Shape, SheetLayout, SIZES};
use image::DynamicImage;

#[test]
fn catalog_layouts_are_unchanged_and_dense_ones_fit() {
    for (count, batch, canvas) in [(9, "sheet3x3", [160, 120]), (4, "sheet2x2", [240, 160]), (2, "sheet2x2", [320, 120])] {
        assert_eq!(layout(count, batch, canvas), layout_shaped(count, Shape::of_batch(batch), canvas));
    }
    let labels: Vec<&str> = SIZES.iter().map(|s| s.0).collect();
    for (count, most, long_side) in [(16, 4, 2048), (25, 5, 2048), (36, 6, 4096), (50, 8, 4096)] {
        let plan = layout_shaped(count, Shape { most, long_side }, [160, 120]);
        let [width, height] = plan.size.map(i64::from);
        assert!(labels.contains(&plan.aspect.as_str()) && width.max(height) == i64::from(long_side), "{count} {most}: {plan:?}");
        assert!(plan.grid[0] <= most && plan.grid[1] <= most && plan.grid[0] * plan.grid[1] >= count);
        for cell in &plan.cells {
            let [x, y, w, h] = cell.bbox;
            assert!(0 < x && 0 < y && x + w < width && y + h < height, "{count}: {cell:?}");
            assert!((w as f64 / h as f64 - 4.0 / 3.0).abs() < 0.02);
        }
    }
    assert_eq!(layout_shaped(16, Shape { most: 4, long_side: 2048 }, [160, 120]).grid, [4, 4]);
    let big = layout_shaped(16, Shape { most: 4, long_side: 4096 }, [160, 120]);
    let small = layout_shaped(16, Shape { most: 4, long_side: 2048 }, [160, 120]);
    assert_eq!((big.size, big.aspect.clone()), (small.size.map(|v| v * 2), small.aspect.clone()), "4096 doubles the sheet");
}

#[test]
fn composed_keys_must_share_a_canvas_and_fit_their_grid() {
    let keys = [("mbti/a", Some((160, 120))), ("mbti/b", Some((160, 120))), ("enneagram/c", Some((160, 120))), ("palace/hall", Some((160, 120))), ("empty/x", Some((240, 160)))];
    let tree = Tree::new("compose", &keys);
    let catalog = Catalog::load(&tree.dir("catalog.json")).expect("catalog");
    let list = |keys: &[&str]| keys.iter().map(|k| k.to_string()).collect::<Vec<_>>();
    let entries = compose_entries(&catalog, &list(&["enneagram/c", "mbti/a", "mbti/b"])).expect("same canvas");
    assert_eq!(entries.iter().map(|e| e.key.as_str()).collect::<Vec<_>>(), ["enneagram/c", "mbti/a", "mbti/b"], "the given order");
    assert!(compose_entries(&catalog, &list(&["mbti/a", "empty/x"])).unwrap_err().contains("canvas"));
    assert!(compose_entries(&catalog, &list(&["mbti/a", "palace/hall"])).is_err(), "a canvas-fit room does not mix with trimmed cards");
    assert!(compose_entries(&catalog, &list(&["mbti/a", "mbti/a"])).unwrap_err().contains("twice"));
    assert!(compose_entries(&catalog, &list(&["mbti/zz"])).is_err());
    assert!(compose_entries(&catalog, &[]).is_err());
    let shape = Shape { most: 1, long_side: 2048 };
    assert!(write_sheet_shaped(PACK, "pilot-x", &entries, &catalog.templates, &tree.dir("sheets"), &tree.dir("refs"), true, shape).unwrap_err().contains("do not fit a 1x1 grid"));
}

#[test]
fn a_composed_sheet_is_sliced_like_any_other() {
    let names: Vec<String> = (0..5).map(|i| format!("mbti/t{i}")).chain((0..4).map(|i| format!("enneagram/e{i}"))).collect();
    let keys: Vec<(&str, Option<(u32, u32)>)> = names.iter().map(|k| (k.as_str(), Some((160, 120)))).collect();
    let tree = Tree::new("composed", &keys);
    let catalog = Catalog::load(&tree.dir("catalog.json")).expect("catalog");
    let entries = compose_entries(&catalog, &names).expect("entries");
    let shape = Shape { most: 4, long_side: 2048 };
    let layout: SheetLayout = write_sheet_shaped(PACK, "pilot-g4-01", &entries, &catalog.templates, &tree.dir("sheets"), &tree.dir("refs"), true, shape).expect("sheet");
    assert_eq!((layout.grid, layout.cells.len(), layout.id.as_str()), ([3, 3], 9, "pilot-g4-01"), "nine cells take a 3x3 grid within 4x4");
    let text = std::fs::read_to_string(tree.dir("sheets").join("pilot-g4-01.txt")).expect("prompt");
    assert!(text.contains("Row 1, cell 1:") && text.contains("Row 3, cell 3:"), "{text}");
    let mut body = String::new();
    for cell in &layout.cells {
        let [x, y, w, h] = cell.bbox.map(|v| v as f64);
        body += &ellipse((x + w * 0.2, y + h * 0.15, x + w * 0.8, y + h * 0.85), &css([40, 160, 120]));
    }
    save(&DynamicImage::ImageRgb8(scene((layout.size[0], layout.size[1]), MAGENTA, &body)), &tree.dir("inbox").join("pilot-g4-01.png"));
    assert!(!tree.run(|o| o.sheets = vec!["pilot-g4-01".into()]), "every cell is written");
    let coverage = tree.manifest()["coverage"].as_object().cloned().unwrap_or_default();
    assert_eq!(coverage.len(), 9);
}
