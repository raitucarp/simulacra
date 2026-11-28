//! `illustration-catalog [--assets DIR] [--subjects FILE] [--styles DIR] [--locale FILE] [--out FILE]`:
//! builds `tools/illustrations/catalog.json`; rebuild it after editing `subjects.json`,
//! `styles/<pack>.md` or the SVGs.

use super::locale::flatten_locale;
use super::templates::extract_templates;
use super::{build, Catalog, CatalogInputs, Subjects};
use crate::illustration_tools::args::Args;
use crate::illustration_tools::jsonio::write_text;
use crate::illustration_tools::paths::{self, PACK_IDS};
use std::collections::BTreeMap;
use std::path::Path;
use std::process::ExitCode;

/// Runs the command; prints a summary of the catalog.
pub fn main(args: impl IntoIterator<Item = String>) -> ExitCode {
    match run(args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("illustration-catalog: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: impl IntoIterator<Item = String>) -> Result<(), String> {
    let args = Args::parse(args, &[], &["assets", "subjects", "styles", "locale", "out"])?;
    let assets = std::path::absolute(args.path("assets").unwrap_or_else(paths::assets_dir)).map_err(|e| e.to_string())?;
    let styles = args.path("styles").unwrap_or_else(paths::styles_dir);
    let templates: BTreeMap<_, _> = PACK_IDS.iter().map(|pack| (pack.to_string(), extract_templates(&styles, pack))).collect();
    let subjects = Subjects::load(&args.path("subjects").unwrap_or_else(paths::subjects_file))?;
    let locale = flatten_locale(&args.path("locale").unwrap_or_else(paths::locale_en));
    let repo = paths::repo_root();
    let catalog = build(CatalogInputs { assets: &assets, subjects: &subjects, templates, locale: &locale, repo: &repo })?;
    let out = args.path("out").unwrap_or_else(paths::catalog_file);
    write_catalog(&out, &catalog)?;
    report(&catalog, &out);
    Ok(())
}

/// Writes `catalog` as pretty JSON (fields in their natural order).
pub fn write_catalog(out: &Path, catalog: &Catalog) -> Result<(), String> {
    let text = serde_json::to_string_pretty(catalog).map_err(|e| e.to_string())?;
    write_text(out, &(text + "\n"))
}

/// Entries per group, batches and sheets.
fn report(catalog: &Catalog, out: &Path) {
    println!("{}: {} entries", out.display(), catalog.entries.len());
    for group in &catalog.groups {
        println!("  {:<22} {}", group.name, group.count);
    }
    let mut batches: BTreeMap<&str, usize> = BTreeMap::new();
    catalog.entries.iter().for_each(|entry| *batches.entry(entry.batch.as_str()).or_default() += 1);
    let sheets: std::collections::HashSet<&String> = catalog.entries.iter().filter_map(|entry| entry.sheet.as_ref()).collect();
    let counts: Vec<String> = batches.iter().map(|(name, count)| format!("{name} {count}")).collect();
    println!("  batches: {}; {} sheets", counts.join(", "), sheets.len());
    let missing: Vec<&str> = catalog.templates.iter().filter(|(_, t)| t.placeholder).map(|(pack, _)| pack.as_str()).collect();
    if !missing.is_empty() {
        println!("  PLACEHOLDER prompt templates in use for: {} (styles/<pack>.md missing or incomplete)", missing.join(", "));
    }
}
