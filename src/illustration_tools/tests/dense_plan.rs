//! The dense batch plan: which keys are still to make, how they are grouped into 4×4 and 3×3
//! sheets across groups, the sheet ids, the job order, and the plan `illustration-gemini` reads.

use super::helpers::Scratch;
use super::process::{Tree, PACK};
use crate::illustration_tools::catalog::{Catalog, Entry};
use crate::illustration_tools::gemini::plan::planned_ids;
use crate::illustration_tools::jsonio::write_json;
use crate::illustration_tools::sheets::dense::{covered_by_inbox, dense_grid, pending, plan_dense, DenseJob, DensePlan, PLAN_FILE};
use std::collections::{BTreeMap, HashSet};

/// A catalog entry of `key` with a canvas, fit, layering and batch.
fn entry(order: usize, key: &str, canvas: [u32; 2], fit: &str, layered: bool, batch: &str) -> Entry {
    Entry {
        key: key.into(),
        group: key.split('/').next().unwrap_or(key).into(),
        order,
        source: String::new(),
        canvas,
        aspect: String::new(),
        stored: canvas,
        fit: fit.into(),
        layered,
        role: "none".into(),
        generate: true,
        batch: batch.into(),
        sheet: None,
        subject: key.into(),
        context: None,
        cell: key.into(),
        constraints: Vec::new(),
        prompts: BTreeMap::new(),
    }
}

/// A catalog-ordered list: a splash single, 20 MBTI and 4 Enneagram cards, 5 empty states, 10
/// face layers, a palace room and two 64×64 symbols.
fn sample() -> Vec<Entry> {
    let mut entries = vec![entry(0, "splash/brand", [160, 120], "trim", false, "single")];
    let mut push = |key: String, canvas: [u32; 2], fit: &str, layered: bool, batch: &str| {
        let order = entries.len();
        entries.push(entry(order, &key, canvas, fit, layered, batch));
    };
    (0..5).for_each(|i| push(format!("empty/e{i}"), [240, 160], "trim", false, "sheet2x2"));
    push("palace/hall".into(), [160, 120], "canvas", false, "single");
    (0..20).for_each(|i| push(format!("mbti/m{i:02}"), [160, 120], "trim", false, "sheet3x3"));
    (0..4).for_each(|i| push(format!("enneagram/n{i}"), [160, 120], "trim", false, "sheet3x3"));
    (0..2).for_each(|i| push(format!("symbols/s{i}"), [64, 64], "trim", false, "sheet3x3"));
    (0..10).for_each(|i| push(format!("portrait/face/f{i}"), [256, 256], "canvas", true, "sheet3x3"));
    entries
}

#[test]
fn keys_pack_into_5x5_4x4_and_3x3_sheets_across_groups() {
    let entries = sample();
    let refs: Vec<&Entry> = entries.iter().collect();
    assert_eq!((dense_grid(&entries[1]), dense_grid(&entries[7]), dense_grid(&entries[31]), dense_grid(&entries[33])), (3, 4, 5, 3), "240x160: 3x3; 160x120: 4x4; 64x64: 5x5; layers: 3x3");
    let jobs = plan_dense(&refs);
    let summary: Vec<(&str, usize, usize)> = jobs.iter().map(|j| (j.id.as_str(), j.grid, j.keys.len())).collect();
    assert_eq!(
        summary,
        [("splash/brand", 0, 1), ("empty-d3-01", 3, 5), ("palace/hall", 0, 1), ("mbti-d4-01", 4, 16), ("mbti-d4-02", 4, 8), ("symbols-d5-01", 5, 2), ("portrait-d3-01", 3, 9), ("portrait/face/f9", 0, 1)],
        "catalog order; singles stay singles; a lone remainder becomes a single"
    );
    let mixed = &jobs[4];
    assert_eq!((mixed.group.as_str(), mixed.keys.first().map(String::as_str), mixed.keys.last().map(String::as_str)), ("mbti", Some("mbti/m16"), Some("enneagram/n3")), "groups mix when canvas, fit and layering match");
    assert!(!jobs.iter().any(|j| j.keys.contains(&"palace/hall".to_string()) && !j.is_single()), "a canvas-fit room never joins trimmed cards");
    let all: Vec<&String> = jobs.iter().flat_map(|j| &j.keys).collect();
    assert_eq!(all.len(), entries.len());
    assert_eq!(all.iter().collect::<HashSet<_>>().len(), entries.len(), "every key exactly once");
}

#[test]
fn only_keys_without_an_inbox_image_or_pack_file_are_planned() {
    let keys = [("spot/a", Some((160, 120))), ("spot/b", Some((160, 120))), ("mbti/x", Some((160, 120))), ("mbti/y", Some((160, 120))), ("empty/a", Some((240, 160))), ("empty/b", Some((240, 160))), ("portrait/accessory/none", None)];
    let tree = Tree::new("denseplan", &keys);
    let catalog = Catalog::load(&tree.dir("catalog.json")).expect("catalog");
    let (inbox, sheets) = (tree.dir("inbox").join(PACK), tree.dir("sheets"));
    std::fs::create_dir_all(inbox.join("empty")).and_then(|()| std::fs::create_dir_all(inbox.join("_rejected"))).expect("inbox");
    std::fs::create_dir_all(&sheets).expect("sheets");
    std::fs::write(inbox.join("spot-01.jpg"), b"x").expect("a catalog sheet without its json");
    std::fs::write(inbox.join("empty").join("a.jpg"), b"x").expect("a single");
    std::fs::write(inbox.join("adhoc-1.png"), b"x").expect("an ad-hoc sheet");
    std::fs::write(sheets.join("adhoc-1.json"), r#"{"id":"adhoc-1","pack":"flat","grid":[1,1],"size":[2048,2048],"aspect":"1:1","gutter":10,"canvas":[160,120],"layered":false,"fit":"trim","cells":[{"row":0,"col":0,"box":[1,1,9,9],"slot":[0,0,10,10],"key":"mbti/x"}]}"#).expect("its json");
    std::fs::write(inbox.join("_rejected").join("mbti-y.jpg"), b"x").expect("a rejected image");
    let mut done = covered_by_inbox(&catalog, &inbox, &sheets);
    assert_eq!(done.iter().map(String::as_str).collect::<HashSet<_>>(), HashSet::from(["spot/a", "spot/b", "empty/a", "mbti/x"]), "_rejected/ is ignored");
    done.insert("empty/b".into()); // already in pack.json
    let left: Vec<&str> = pending(&catalog, &done).iter().map(|e| e.key.as_str()).collect();
    assert_eq!(left, ["mbti/y"], "the blank layer is never generated");
}

#[test]
fn illustration_gemini_takes_the_plan_in_order() {
    let tmp = Scratch::new("planfile");
    let job = |id: &str, group: &str, grid: usize| DenseJob { id: id.into(), group: group.into(), grid, keys: vec![format!("{group}/k")] };
    let plan = DensePlan { pack: PACK.into(), jobs: vec![job("splash/brand", "splash", 0), job("mbti-d4-01", "mbti", 4), job("mbti-d4-02", "mbti", 4), job("portrait-d3-01", "portrait", 3)] };
    write_json(&tmp.path().join(PLAN_FILE), &plan).expect("plan");
    assert_eq!(planned_ids(tmp.path(), None).expect("all"), ["splash/brand", "mbti-d4-01", "mbti-d4-02", "portrait-d3-01"]);
    assert_eq!(planned_ids(tmp.path(), Some("mbti")).expect("one group"), ["mbti-d4-01", "mbti-d4-02"]);
    assert!(planned_ids(&tmp.path().join("none"), None).unwrap_err().contains("--plan dense"));
}
