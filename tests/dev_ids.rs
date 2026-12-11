//! Developer API element ids (WS1, U1.9): every id in `src/ui/dev_ids/` is unique, listed in
//! `ALL`, and applied somewhere under `src/ui` (as `dev_ids::NAME`), so the catalogue never
//! names a surface the UI does not register.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

/// The catalogue files; `ALL` is in the first.
const CATALOGUE: &[&str] =
    &["src/ui/dev_ids/mod.rs", "src/ui/dev_ids/buttons.rs", "src/ui/dev_ids/guides.rs", "src/ui/dev_ids/journey.rs", "src/ui/dev_ids/rows.rs", "src/ui/dev_ids/workspaces.rs", "src/ui/dev_ids/properties.rs", "src/ui/dev_ids/provenance.rs"];
const CATALOGUE_DIR: &str = "dev_ids";
const UI_ROOT: &str = "src/ui";

fn collect_rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_rust_files(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

/// `(NAME, "value")` of every `pub const NAME: &str = "value";`.
fn catalogue() -> Vec<(String, String)> {
    let source: String = CATALOGUE.iter().map(|path| fs::read_to_string(path).expect("a catalogue file")).collect::<Vec<_>>().join("\n");
    source
        .lines()
        .filter_map(|line| line.trim().strip_prefix("pub const "))
        .filter_map(|rest| rest.split_once(": &str = \""))
        .map(|(name, value)| (name.to_string(), value.trim_end_matches("\";").to_string()))
        .collect()
}

#[test]
fn catalogue_ids_are_unique_and_listed() {
    let ids = catalogue();
    assert!(ids.len() >= 100, "only {} ids", ids.len());
    let values: BTreeSet<&str> = ids.iter().map(|(_, value)| value.as_str()).collect();
    assert_eq!(values.len(), ids.len(), "two ids share a value");
    let source = fs::read_to_string(CATALOGUE[0]).expect("the catalogue");
    let all = source.split("pub const ALL").nth(1).and_then(|rest| rest.split("];").next()).expect("an ALL list");
    let listed: BTreeSet<&str> = all.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).collect();
    for (name, _) in &ids {
        assert!(listed.contains(name.as_str()), "{name} is not in ALL");
    }
}

#[test]
fn every_catalogue_id_is_used_in_the_ui() {
    let mut files = Vec::new();
    collect_rust_files(Path::new(UI_ROOT), &mut files);
    let sources: Vec<String> = files
        .iter()
        .filter(|path| !path.parent().is_some_and(|dir| dir.ends_with(CATALOGUE_DIR)))
        .map(|path| fs::read_to_string(path).expect("a source file"))
        .collect();
    let unused: Vec<String> = catalogue()
        .into_iter()
        .map(|(name, _)| name)
        .filter(|name| !sources.iter().any(|source| source.contains(&format!("dev_ids::{name}"))))
        .collect();
    assert!(unused.is_empty(), "ids never applied: {unused:?}");
}
