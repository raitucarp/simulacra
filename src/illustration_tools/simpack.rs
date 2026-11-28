//! `illustration-simpack <pack> [--src DIR] [--out DIR]`: a downloadable `.simpack` of a
//! processed pack folder, written by the app's own [`write_simpack`].
//!
//! Every file is checked against its sha256 in `pack.json` first (the app refuses an archive
//! with any mismatch). Prints the archive's sha256 and size and the entry to paste into
//! `assets/packs/downloadable.json` once it is published.

use super::args::Args;
use super::paths;
use crate::domain::packs::{sha256_hex, PackManifest, MANIFEST_FILE};
use crate::packs::write_simpack;
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::Path;
use std::process::ExitCode;

/// Stands in for the release asset URL until the archive is published.
pub const URL_PLACEHOLDER: &str = "<release asset URL, filled when published>";

/// An entry of `assets/packs/downloadable.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DownloadEntry {
    pub id: String,
    pub name: String,
    pub description: String,
    pub version: String,
    pub url: String,
    pub sha256: String,
    pub bytes: u64,
}

/// Every coverage file of `manifest` under `src` that is missing or does not match.
pub fn verify(src: &Path, manifest: &PackManifest) -> Vec<String> {
    let mut problems = Vec::new();
    for (key, entry) in &manifest.coverage {
        match std::fs::read(src.join(&entry.file)) {
            Err(_) => problems.push(format!("{key}: missing {}", entry.file)),
            Ok(data) if sha256_hex(&data) != entry.sha256 => problems.push(format!("{key}: sha256 of {} does not match pack.json", entry.file)),
            Ok(_) => {}
        }
    }
    problems
}

/// Builds `out_file` from the pack folder `src`; its downloadable entry.
pub fn build(src: &Path, out_file: &Path) -> Result<DownloadEntry, String> {
    let json = std::fs::read_to_string(src.join(MANIFEST_FILE)).map_err(|_| format!("no {MANIFEST_FILE} in {}", src.display()))?;
    let manifest = PackManifest::parse(&json).map_err(|e| format!("{}: {e:?}", src.join(MANIFEST_FILE).display()))?;
    let problems = verify(src, &manifest);
    if !problems.is_empty() {
        return Err(format!("refusing to pack:\n  {}", problems.join("\n  ")));
    }
    let mut files = BTreeMap::new();
    for entry in manifest.coverage.values() {
        files.insert(entry.file.clone(), std::fs::read(src.join(&entry.file)).map_err(|e| format!("{}: {e}", entry.file))?);
    }
    let archive = write_simpack(&manifest, &files).map_err(|e| format!("{e:?}"))?;
    if let Some(parent) = out_file.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    std::fs::write(out_file, &archive).map_err(|e| format!("{}: {e}", out_file.display()))?;
    Ok(DownloadEntry {
        id: manifest.id.clone(),
        name: manifest.name.clone(),
        description: manifest.description.clone(),
        version: manifest.version.clone(),
        url: URL_PLACEHOLDER.to_string(),
        sha256: sha256_hex(&archive),
        bytes: archive.len() as u64,
    })
}

/// Runs the command.
pub fn main(args: impl IntoIterator<Item = String>) -> ExitCode {
    match run(args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("illustration-simpack: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: impl IntoIterator<Item = String>) -> Result<(), String> {
    let args = Args::parse(args, &[], &["src", "out"])?;
    let [pack] = args.positional.as_slice() else { return Err("usage: illustration-simpack <pack> [--src DIR] [--out DIR]".into()) };
    let src = args.path("src").unwrap_or_else(|| paths::pack_out_dir(pack, None));
    let manifest: serde_json::Value = super::jsonio::read_json(&src.join(MANIFEST_FILE))?.unwrap_or_default();
    let version = manifest.get("version").and_then(|v| v.as_str()).unwrap_or("0");
    let out_file = args.path("out").unwrap_or_else(paths::work_dir).join(format!("{pack}-{version}.simpack"));
    let entry = build(&src, &out_file)?;
    let files = manifest.get("coverage").and_then(|c| c.as_object()).map_or(0, |c| c.len());
    println!("{}: {} bytes, sha256 {}, {files} files", out_file.display(), entry.bytes, entry.sha256);
    println!("downloadable.json entry:");
    println!("{}", serde_json::to_string_pretty(&entry).map_err(|e| e.to_string())?);
    Ok(())
}
