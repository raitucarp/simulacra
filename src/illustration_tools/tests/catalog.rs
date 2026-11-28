//! The catalog: entries, batches, sheet ids, subjects, prompts and the style templates.

use super::helpers::{asset_tree, Scratch};
use crate::illustration_tools::catalog::cli::write_catalog;
use crate::illustration_tools::catalog::locale::{flatten, flatten_locale};
use crate::illustration_tools::catalog::templates::{extract_templates, fenced};
use crate::illustration_tools::catalog::{build, Catalog, CatalogInputs, Subjects};
use crate::illustration_tools::paths::{self, PACK_IDS};
use serde_json::json;
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

/// The catalog of a tree of `keys`, without style guides.
pub fn build_tree(root: &Path, keys: &[(&str, Option<(u32, u32)>)], subjects: &Subjects, locale: &HashMap<String, String>) -> Catalog {
    let assets = asset_tree(root, keys);
    let templates: BTreeMap<_, _> = PACK_IDS.iter().map(|p| (p.to_string(), extract_templates(&root.join("no-styles"), p))).collect();
    build(CatalogInputs { assets: &assets, subjects, templates, locale, repo: &paths::repo_root() }).expect("catalog")
}

#[test]
fn batches_sheets_and_order() {
    let tmp = Scratch::new("catalog");
    let mut keys: Vec<(String, Option<(u32, u32)>)> = (0..10).map(|i| (format!("mbti/t{i:02}"), Some((160, 120)))).collect();
    for (key, size) in [("mbti/intj", Some((160, 120))), ("splash/brand", Some((160, 120))), ("empty/a", Some((240, 160))), ("empty/b", Some((240, 160)))] {
        keys.push((key.into(), size));
    }
    for (key, size) in [("vault/subject_index", Some((320, 120))), ("palace/hall", Some((160, 120))), ("palace/study", Some((160, 120)))] {
        keys.push((key.into(), size));
    }
    for (key, size) in [("portrait/face/round", Some((256, 256))), ("portrait/face/oval", Some((256, 256))), ("portrait/accessory/none", None)] {
        keys.push((key.into(), size));
    }
    let borrowed: Vec<(&str, Option<(u32, u32)>)> = keys.iter().map(|(k, s)| (k.as_str(), *s)).collect();
    let locale = HashMap::from([("traits.mbti.intj".to_string(), "INTJ".to_string()), ("traits.mbti.intj.desc".to_string(), "Plans.".to_string())]);
    let data = build_tree(tmp.path(), &borrowed, &Subjects::default(), &locale);
    let entries = data.by_key();
    assert_eq!(entries.len(), keys.len());
    let groups: Vec<&str> = data.groups.iter().map(|g| g.name.as_str()).collect();
    assert_eq!(groups, ["splash", "empty", "palace", "vault", "mbti", "portrait"]);
    assert_eq!(entries["splash/brand"].batch, "single");
    assert_eq!(entries["vault/subject_index"].batch, "single", "a group of one is a single");
    assert_eq!((entries["palace/hall"].batch.as_str(), entries["palace/hall"].fit.as_str()), ("single", "canvas"));
    assert!(entries["palace/hall"].constraints.join(" ").contains("door at (0.15, 0.52)"));
    assert_eq!((entries["empty/a"].batch.as_str(), entries["empty/a"].sheet.as_deref()), ("sheet2x2", Some("empty-01")));
    let count = |id: &str| data.entries.iter().filter(|e| e.sheet.as_deref() == Some(id)).count();
    assert_eq!((count("trait-mbti-01"), count("trait-mbti-02")), (9, 2));
    let face = &entries["portrait/face/round"];
    assert_eq!((face.batch.as_str(), face.layered, face.stored, face.role.as_str()), ("sheet3x3", true, [512, 512], "skin"));
    assert_eq!(face.sheet.as_deref(), Some("layer-portrait-face-01"));
    assert!(face.constraints.join(" ").contains("#808080"));
    let blank = &entries["portrait/accessory/none"];
    assert_eq!((blank.generate, blank.batch.as_str(), blank.sheet.as_deref()), (false, "single", None));
    assert_eq!(data.entries.iter().map(|e| e.order).collect::<Vec<_>>(), (0..keys.len()).collect::<Vec<_>>());
}

#[test]
fn subjects_and_prompts() {
    let tmp = Scratch::new("subjects");
    let subjects = Subjects::from_value(&json!({"groups": {}, "items": {"empty/a": {"subject": "a quiet desk", "constraints": ["one lamp"]}}}));
    let locale = HashMap::from([("traits.mbti.intj".to_string(), "INTJ · Architect".to_string())]);
    let data = build_tree(tmp.path(), &[("empty/a", Some((240, 160))), ("mbti/intj", Some((160, 120)))], &subjects, &locale);
    let entries = data.by_key();
    assert_eq!(entries["empty/a"].subject, "a quiet desk");
    assert_eq!(entries["empty/a"].constraints[0], "one lamp");
    let card = &entries["mbti/intj"].subject;
    assert!(card.contains("the idea of architect") && !card.contains("INTJ"), "the code is dropped: {card}");
    assert!(!card.contains('\'') && card.contains("wordless"), "no quoted name to copy as a caption: {card}");
    for pack in PACK_IDS {
        let prompt = &entries["empty/a"].prompts[pack];
        assert!(prompt.contains("a quiet desk") && prompt.contains("240x160") && !prompt.contains("{subject}"), "{prompt}");
        assert!(prompt.contains("One lamp."), "constraints become sentences: {prompt}");
    }
    assert!(data.templates.values().all(|t| t.placeholder));
}

#[test]
fn fenced_templates_are_extracted() {
    let tmp = Scratch::new("styles");
    let styles = tmp.path().join("styles");
    std::fs::create_dir_all(&styles).expect("styles");
    std::fs::write(styles.join("flat.md"), "# Flat\n\n```prompt\nFLAT {subject} {canvas}\n```\n\n```sheet-prompt\r\nSHEET {rows}x{cols}\r\n{cells}\r\n```\n").expect("style");
    let templates = extract_templates(&styles, "flat");
    assert_eq!(templates.prompt, "FLAT {subject} {canvas}");
    assert_eq!(templates.sheet_prompt, "SHEET {rows}x{cols}\r\n{cells}");
    assert!(!templates.placeholder);
    assert_eq!(fenced("```prompts\nno\n```", "prompt"), None, "the info string must match exactly");
    assert!(extract_templates(&styles, "cozy").placeholder);
}

#[test]
fn the_locale_is_flattened_like_the_original_tooling() {
    let text = "traits:\n  mbti:\n    intj: \"INTJ · Architect\"\n    # a comment\n    intj_desc: Plans \"ahead\"\n  quoted: \"say \\\"hi\\\"\"\nnext: 1\n";
    let locale = flatten(text);
    assert_eq!(locale["traits.mbti.intj"], "INTJ · Architect");
    assert_eq!(locale["traits.mbti.intj_desc"], "Plans \"ahead\"");
    assert_eq!(locale["traits.quoted"], "say \"hi\"");
    assert_eq!(locale["next"], "1");
    assert!(!flatten_locale(&paths::locale_en()).is_empty());
}

#[test]
fn the_catalog_json_round_trips() {
    let tmp = Scratch::new("roundtrip");
    let data = build_tree(tmp.path(), &[("empty/a", Some((240, 160))), ("empty/b", Some((240, 160)))], &Subjects::default(), &HashMap::new());
    let out = tmp.path().join("catalog.json");
    write_catalog(&out, &data).expect("written");
    assert_eq!(Catalog::load(&out).expect("read"), data);
}

#[test]
fn the_real_tree_has_one_entry_per_svg() {
    let templates: BTreeMap<_, _> = PACK_IDS.iter().map(|p| (p.to_string(), extract_templates(&paths::styles_dir(), p))).collect();
    let subjects = Subjects::load(&paths::subjects_file()).expect("subjects");
    let locale = flatten_locale(&paths::locale_en());
    let data = build(CatalogInputs { assets: &paths::assets_dir(), subjects: &subjects, templates, locale: &locale, repo: &paths::repo_root() }).expect("catalog");
    let mut svgs = 0;
    let mut stack = vec![paths::assets_dir()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(dir).expect("assets").flatten() {
            if entry.path().is_dir() {
                stack.push(entry.path());
            } else if entry.path().extension().is_some_and(|e| e == "svg") {
                svgs += 1;
            }
        }
    }
    assert_eq!(data.entries.len(), svgs);
    assert_eq!(data.groups.iter().map(|g| g.count).sum::<usize>(), svgs);
    assert_eq!(data.groups[0].name, "splash");
    for entry in &data.entries {
        let [width, height] = entry.canvas;
        if entry.batch == "sheet3x3" {
            assert!(entry.layered || (width <= 160 && height <= 120), "{}", entry.key);
        }
        if ["splash", "palace"].contains(&entry.group.as_str()) {
            assert_eq!(entry.batch, "single", "{}", entry.key);
        }
        assert!(crate::domain::packs::is_safe_key(&entry.key), "{}", entry.key);
        assert!(entry.source.starts_with("assets/illustrations/"), "{}", entry.source);
    }
    assert!(data.templates.values().all(|t| !t.placeholder), "every style guide has both blocks");
}
