//! `illustration-sheets <pack> --plan dense [--dry-run] [--size 2048|4096] [--placeholder]`:
//! plans the remaining keys densely, writes their sheets and `sheets/<pack>/plan-dense.json`
//! for `illustration-gemini <pack> --plan dense`; `--dry-run` only prints the counts and cost.

use super::dense::{covered_by_inbox, pending, plan_dense, DenseJob, DensePlan, PLAN_FILE};
use super::{layout_shaped, prompt, write_sheet_shaped, Shape};
use crate::illustration_tools::args::Args;
use crate::illustration_tools::catalog::{Catalog, Entry};
use crate::illustration_tools::gemini::cost::{estimate, usd};
use crate::illustration_tools::jsonio::{read_json, write_json};
use crate::illustration_tools::paths;
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

/// The API image size the estimate assumes.
const ESTIMATE_SIZE: &str = "2K";

/// The keys a pack's `pack.json` already covers.
fn pack_keys(pack: &str) -> Vec<String> {
    let manifest: serde_json::Value = read_json(&paths::pack_out_dir(pack, None).join("pack.json")).ok().flatten().unwrap_or_default();
    manifest.get("coverage").and_then(|c| c.as_object()).map(|c| c.keys().cloned().collect()).unwrap_or_default()
}

/// The prompt a job sends: its sheet prompt, or the single's catalog prompt.
fn job_prompt(catalog: &Catalog, pack: &str, job: &DenseJob, by_key: &HashMap<String, Entry>, long_side: u32) -> String {
    let entries: Vec<Entry> = job.keys.iter().filter_map(|key| by_key.get(key).cloned()).collect();
    if job.is_single() || entries.is_empty() {
        return entries.first().and_then(|e| e.prompts.get(pack).cloned()).unwrap_or_default();
    }
    let plan = layout_shaped(entries.len(), Shape { most: job.grid, long_side }, entries[0].canvas);
    let template = catalog.templates.get(pack).map(|t| t.sheet_prompt.as_str()).unwrap_or("{cells}");
    prompt(template, &entries, &plan)
}

/// Prints the counts per grid and per group and the estimated cost.
fn report(pack: &str, jobs: &[DenseJob], done: usize, cost: f64) {
    let keys: usize = jobs.iter().map(|j| j.keys.len()).sum();
    println!("dense plan for {pack}: {keys} keys to make ({done} already in the inbox or pack.json)");
    for (label, grid) in [("5x5 sheets", 5), ("4x4 sheets", 4), ("3x3 sheets", 3), ("singles", 0)] {
        let of_grid: Vec<&DenseJob> = jobs.iter().filter(|j| j.grid == grid).collect();
        println!("  {label:<11} {:>4} jobs, {:>4} keys", of_grid.len(), of_grid.iter().map(|j| j.keys.len()).sum::<usize>());
    }
    let mut groups: BTreeMap<&str, [usize; 5]> = BTreeMap::new();
    for job in jobs {
        let row = groups.entry(job.group.as_str()).or_default();
        row[0] += job.keys.len();
        row[match job.grid { 5 => 1, 4 => 2, 3 => 3, _ => 4 }] += 1;
    }
    println!("  {:<24} {:>5} {:>5} {:>5} {:>5} {:>7}", "group (first key)", "keys", "5x5", "4x4", "3x3", "single");
    for (group, [keys, d5, d4, d3, singles]) in &groups {
        println!("  {group:<24} {keys:>5} {d5:>5} {d4:>5} {d3:>5} {singles:>7}");
    }
    println!("{} requests, estimated ~{} at {ESTIMATE_SIZE}", jobs.len(), usd(cost));
}

/// Plans `pack` densely; writes the sheets and the plan file unless `--dry-run`.
pub fn run_dense(pack: &str, catalog: &Catalog, args: &Args, long_side: u32) -> Result<(), String> {
    let sheets = args.path("out").unwrap_or_else(|| paths::sheets_dir().join(pack));
    let mut done = covered_by_inbox(catalog, &paths::inbox_dir().join(pack), &sheets);
    done.extend(pack_keys(pack));
    let entries = pending(catalog, &done);
    let jobs = plan_dense(&entries);
    let by_key = catalog.by_key();
    let cost: f64 = jobs.iter().map(|job| estimate(&job_prompt(catalog, pack, job, &by_key, long_side), ESTIMATE_SIZE)).sum();
    let already = catalog.entries.iter().filter(|e| e.generate).count() - entries.len();
    report(pack, &jobs, already, cost);
    if args.has("dry-run") {
        return Ok(());
    }
    write_plan(pack, catalog, args, &sheets, &jobs, long_side)
}

/// Writes every planned sheet and the plan file.
fn write_plan(pack: &str, catalog: &Catalog, args: &Args, sheets: &Path, jobs: &[DenseJob], long_side: u32) -> Result<(), String> {
    let by_key = catalog.by_key();
    let refs = args.path("refs").unwrap_or_else(paths::refs_dir);
    for job in jobs.iter().filter(|job| !job.is_single()) {
        let entries: Vec<Entry> = job.keys.iter().filter_map(|key| by_key.get(key).cloned()).collect();
        write_sheet_shaped(pack, &job.id, &entries, &catalog.templates, sheets, &refs, args.has("placeholder"), Shape { most: job.grid, long_side })?;
    }
    let file = sheets.join(PLAN_FILE);
    write_json(&file, &DensePlan { pack: pack.to_string(), jobs: jobs.to_vec() })?;
    println!("wrote {} sheets and {}", jobs.iter().filter(|j| !j.is_single()).count(), file.display());
    Ok(())
}
