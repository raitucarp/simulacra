//! A pack folder on disk: its `pack.json` manifest (read by the app's loader,
//! `crate::domain::packs`) and one `<key>.webp` per covered key.

use super::jsonio::{read_json, write_json};
use super::paths::join_key;
use super::pystr::title;
use crate::domain::packs::{is_safe_id, sha256_hex, PackFile, CLASSIC_PACK_ID, MANIFEST_FILE};
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Extension of every pack file.
pub const FILE_EXT: &str = ".webp";
/// Keys shown on a pack's preview card unless `packs.json` says otherwise.
pub const DEFAULT_SAMPLES: [&str; 3] = ["guide/cheer", "spot/ideas", "empty/no_posts"];

/// A pack's identity in `pack.json`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PackMeta {
    pub name: String,
    pub version: String,
    pub description: String,
    pub style: String,
    pub samples: Vec<String>,
}

/// Command-line replacements for `packs.json` values.
#[derive(Debug, Clone, Default)]
pub struct MetaOverrides {
    pub name: Option<String>,
    pub version: Option<String>,
    pub description: Option<String>,
    pub samples: Option<Vec<String>>,
}

/// The identity of `pack`: `packs.json` (at `packs_file`), then `overrides`.
pub fn pack_meta(pack: &str, overrides: &MetaOverrides, packs_file: &Path) -> Result<PackMeta, String> {
    if !is_safe_id(pack) || pack == CLASSIC_PACK_ID {
        return Err(format!("invalid pack id '{pack}': use [a-z0-9_-]+ and never '{CLASSIC_PACK_ID}'"));
    }
    let packs: Value = read_json(packs_file)?.unwrap_or(Value::Null);
    let known = packs.get(pack).cloned().unwrap_or(Value::Null);
    let text = |name: &str, fallback: String| known.get(name).and_then(Value::as_str).map_or(fallback, str::to_string);
    let samples = known.get("samples").and_then(Value::as_array).map(|list| list.iter().filter_map(|s| s.as_str().map(str::to_string)).collect());
    Ok(PackMeta {
        name: overrides.name.clone().unwrap_or_else(|| text("name", title(&pack.replace('_', " ")))),
        version: overrides.version.clone().unwrap_or_else(|| text("version", "1.0.0".into())),
        description: overrides.description.clone().unwrap_or_else(|| text("description", String::new())),
        style: text("style", pack.to_string()),
        samples: overrides.samples.clone().or(samples).unwrap_or_else(|| DEFAULT_SAMPLES.map(str::to_string).to_vec()),
    })
}

/// One pack's output folder.
#[derive(Debug, Clone)]
pub struct PackDir {
    pub root: PathBuf,
    pub pack: String,
    /// Every manifest field but `coverage`, kept as read (unknown fields survive a save).
    fields: Map<String, Value>,
    pub coverage: BTreeMap<String, PackFile>,
}

impl PackDir {
    /// The folder at `root`, its manifest read (when there is one) and its identity set.
    pub fn open(root: &Path, pack: &str, meta: &PackMeta) -> Result<PackDir, String> {
        let mut fields: Map<String, Value> = read_json(&root.join(MANIFEST_FILE))?.unwrap_or_default();
        let coverage = fields.remove("coverage").map(serde_json::from_value).transpose().map_err(|e| format!("{}: coverage: {e}", root.display()))?.unwrap_or_default();
        fields.insert("id".into(), pack.into());
        fields.insert("name".into(), meta.name.clone().into());
        fields.insert("version".into(), meta.version.clone().into());
        fields.insert("description".into(), meta.description.clone().into());
        fields.insert("style".into(), meta.style.clone().into());
        fields.insert("samples".into(), meta.samples.clone().into());
        Ok(PackDir { root: root.to_path_buf(), pack: pack.to_string(), fields, coverage })
    }

    /// A manifest field (`name`, `version`, …) as text.
    pub fn field(&self, name: &str) -> String {
        self.fields.get(name).and_then(Value::as_str).unwrap_or_default().to_string()
    }

    /// Where the file of `key` lives.
    pub fn file_path(&self, key: &str) -> PathBuf {
        join_key(&self.root, &format!("{key}{FILE_EXT}"))
    }

    /// Stores `data` as the file of `key` (rewritten only when it changed) and covers the key.
    pub fn put(&mut self, key: &str, data: &[u8], size: [u32; 2]) -> Result<PackFile, String> {
        let path = self.file_path(key);
        let fail = |e: std::io::Error| format!("{}: {e}", path.display());
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(fail)?;
        }
        if std::fs::read(&path).ok().as_deref() != Some(data) {
            std::fs::write(&path, data).map_err(fail)?;
        }
        let entry = PackFile { file: format!("{key}{FILE_EXT}"), sha256: sha256_hex(data), width: size[0], height: size[1] };
        self.coverage.insert(key.to_string(), entry.clone());
        Ok(entry)
    }

    /// Removes `key` (its file and coverage entry); true when it was there.
    pub fn drop_key(&mut self, key: &str) -> bool {
        let had = self.coverage.remove(key).is_some();
        let path = self.file_path(key);
        had | (path.is_file() && std::fs::remove_file(&path).is_ok())
    }

    /// The manifest as JSON.
    pub fn manifest(&self) -> Value {
        let mut fields = self.fields.clone();
        fields.insert("coverage".into(), serde_json::to_value(&self.coverage).unwrap_or_default());
        Value::Object(fields)
    }

    /// Writes `pack.json` (sorted keys).
    pub fn save(&self) -> Result<(), String> {
        write_json(&self.root.join(MANIFEST_FILE), &self.manifest())
    }
}
