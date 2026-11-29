//! `illustration-sheets <pack> [--group G] [--batch ID]... [--grid N] [--size 2048|4096]
//! [--refs DIR] [--out DIR] [--catalog FILE] [--placeholder]` writes
//! `sheets/<pack>/<id>.{png,txt,json}` for every sheet batch of the catalog (one group's, or the
//! named ids); `--compose ID --keys K1,K2,…` writes one ad-hoc sheet of those keys (they share a
//! canvas), which `illustration-process --sheet ID` slices like any other; `--plan dense
//! [--dry-run]` plans every key still to make ([`super::dense_cli`]).

use super::dense_cli::run_dense;
use super::{sheet_batches, write_sheet_shaped, Shape, LONG_SIDE};
use crate::domain::packs::is_safe_id;
use crate::illustration_tools::args::Args;
use crate::illustration_tools::catalog::{Catalog, Entry};
use crate::illustration_tools::paths::{self, PACK_IDS};
use std::process::ExitCode;

const OPTIONS: [&str; 10] = ["group", "batch", "refs", "out", "catalog", "grid", "size", "compose", "keys", "plan"];

/// Runs the command.
pub fn main(args: impl IntoIterator<Item = String>) -> ExitCode {
    match run(args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("sheets: {message}");
            ExitCode::FAILURE
        }
    }
}

/// The long side `--size` asks for.
fn long_side(args: &Args) -> Result<u32, String> {
    match args.value("size") {
        None => Ok(LONG_SIDE),
        Some("2048") => Ok(2048),
        Some("4096") => Ok(4096),
        Some(other) => Err(format!("--size takes 2048 or 4096, not {other}")),
    }
}

/// The entries of `keys` (in that order), which must share a canvas, fit and layering.
pub fn compose_entries(catalog: &Catalog, keys: &[String]) -> Result<Vec<Entry>, String> {
    let by_key = catalog.by_key();
    let mut entries: Vec<Entry> = Vec::new();
    for key in keys {
        let entry = by_key.get(key).ok_or_else(|| format!("{key}: not in the catalog"))?;
        if entries.iter().any(|e| e.key == *key) {
            return Err(format!("{key}: listed twice"));
        }
        if let Some(first) = entries.first().filter(|f| (f.canvas, &f.fit, f.layered) != (entry.canvas, &entry.fit, entry.layered)) {
            return Err(format!("{key} ({}x{}, {}) does not share the canvas and fit of {} ({}x{}, {})", entry.canvas[0], entry.canvas[1], entry.fit, first.key, first.canvas[0], first.canvas[1], first.fit));
        }
        entries.push(entry.clone());
    }
    if entries.is_empty() {
        return Err("--compose needs --keys K1,K2,…".into());
    }
    Ok(entries)
}

fn run(args: impl IntoIterator<Item = String>) -> Result<(), String> {
    let args = Args::parse(args, &["placeholder", "dry-run"], &OPTIONS)?;
    let pack = match args.positional.as_slice() {
        [pack] if PACK_IDS.contains(&pack.as_str()) => pack.clone(),
        _ => return Err(format!("usage: illustration-sheets <{}> [--group G] [--batch ID]... [--grid N] [--size 2048|4096] [--compose ID --keys K1,K2,…] [--plan dense [--dry-run]] [--placeholder]", PACK_IDS.join("|"))),
    };
    let catalog = Catalog::load(&args.path("catalog").unwrap_or_else(paths::catalog_file))?;
    let (grid, long_side) = (args.number("grid")?, long_side(&args)?);
    match args.value("plan") {
        Some("dense") => return run_dense(&pack, &catalog, &args, long_side),
        Some(other) => return Err(format!("--plan takes dense, not {other}")),
        None => {}
    }
    let batches = match args.value("compose") {
        Some(id) if is_safe_id(id) => {
            let keys: Vec<String> = args.value("keys").unwrap_or_default().split(',').map(str::trim).filter(|k| !k.is_empty()).map(str::to_string).collect();
            vec![(id.to_string(), compose_entries(&catalog, &keys)?)]
        }
        Some(id) => return Err(format!("--compose takes a plain id ([a-z0-9_-]), not {id:?}")),
        None => sheet_batches(&catalog, args.value("group"), &args.values("batch")),
    };
    let out = args.path("out").unwrap_or_else(|| paths::sheets_dir().join(&pack));
    let refs = args.path("refs").unwrap_or_else(paths::refs_dir);
    for (sheet_id, entries) in &batches {
        let most = grid.unwrap_or_else(|| if args.value("compose").is_some() { (entries.len() as f64).sqrt().ceil() as usize } else { Shape::of_batch(&entries[0].batch).most });
        write_sheet_shaped(&pack, sheet_id, entries, &catalog.templates, &out, &refs, args.has("placeholder"), Shape { most: most.max(1), long_side })?;
    }
    println!("sheets: {} sheets for {pack} in {}", batches.len(), out.display());
    Ok(())
}
