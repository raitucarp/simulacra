//! The plan of an `illustration-gemini` run: the jobs of the command line or of the dense plan
//! (those already in the inbox left out), their inputs and request bodies, and the printed cost
//! estimate.

use super::cost::{estimate, image_price, usd};
use super::jobs::{resolve, ApiJob, JobSources};
use super::request::{body, mime_of};
use crate::illustration_tools::args::Args;
use crate::illustration_tools::catalog::Catalog;
use crate::illustration_tools::kit::jobs::is_done;
use crate::illustration_tools::jsonio::read_json;
use crate::illustration_tools::paths::{self, PACK_IDS};
use crate::illustration_tools::sheets::dense::{DensePlan, PLAN_FILE};
use std::path::{Path, PathBuf};

/// The model used unless `--model` says otherwise.
pub const DEFAULT_MODEL: &str = "gemini-nano-banana-2.1";
pub const USAGE: &str = "usage: illustration-gemini <pack> (<sheet-id|key>... | --plan dense [--group G] [--limit N]) [--size 1K|2K|4K] [--model M] [--batch] [--dry-run] [--yes] | illustration-gemini <pack> --collect [--wait]";

/// What to run.
pub struct Plan {
    pub pack: String,
    pub jobs: Vec<ApiJob>,
    pub size: String,
    pub model: String,
    pub anchor: PathBuf,
    pub inbox: PathBuf,
}

/// The job ids of `sheets/<pack>/plan-dense.json` (only `group`'s when given), in order.
pub fn planned_ids(sheets: &Path, group: Option<&str>) -> Result<Vec<String>, String> {
    let file = sheets.join(PLAN_FILE);
    let plan: DensePlan = read_json(&file)?.ok_or_else(|| format!("no {} (run illustration-sheets <pack> --plan dense)", file.display()))?;
    Ok(plan.jobs.into_iter().filter(|job| group.is_none_or(|g| job.group == g)).map(|job| job.id).collect())
}

/// The ids to run and how many at most: listed ones, or those of `--plan dense`.
fn job_ids(args: &Args, listed: &[String], sheets: &Path) -> Result<(Vec<String>, Option<usize>), String> {
    match args.value("plan") {
        Some("dense") if listed.is_empty() => Ok((planned_ids(sheets, args.value("group"))?, args.number("limit")?)),
        None if !listed.is_empty() => Ok((listed.to_vec(), None)),
        _ => Err(USAGE.into()),
    }
}

/// The jobs and settings of the command line (the jobs already in the inbox left out).
pub fn plan(args: &Args) -> Result<Plan, String> {
    let [pack, listed @ ..] = args.positional.as_slice() else { return Err(USAGE.into()) };
    if !PACK_IDS.contains(&pack.as_str()) {
        return Err(USAGE.into());
    }
    let sheets = paths::sheets_dir().join(pack);
    let (ids, limit) = job_ids(args, listed, &sheets)?;
    let size = args.value("size").unwrap_or("2K").to_string();
    image_price(&size).ok_or_else(|| format!("--size takes 1K, 2K or 4K, not {size}"))?;
    let catalog = Catalog::load(&paths::catalog_file())?;
    let sources = JobSources { catalog: &catalog, pack, sheets: &sheets, refs_magenta: &paths::refs_magenta_dir() };
    let inbox = paths::inbox_dir().join(pack);
    let mut jobs = Vec::new();
    for id in &ids {
        if limit.is_some_and(|limit| jobs.len() >= limit) {
            break;
        }
        let job = resolve(&sources, id)?;
        if !job.reference.is_file() {
            return Err(format!("{id}: no reference image {}", job.reference.display()));
        }
        if is_done(&inbox, id) {
            println!("  skip  {id}: already in the inbox (move its file away to generate it again)");
            continue;
        }
        jobs.push(job);
    }
    let anchor = paths::anchors_dir().join(format!("{pack}-1.jpg"));
    let model = args.value("model").unwrap_or(DEFAULT_MODEL).to_string();
    Ok(Plan { pack: pack.clone(), jobs, size, model, anchor, inbox })
}

/// The anchor's and the reference's bytes.
pub fn inputs(plan: &Plan, job: &ApiJob) -> Result<(Vec<u8>, Vec<u8>), String> {
    let read = |path: &Path| std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()));
    Ok((read(&plan.anchor)?, read(&job.reference)?))
}

/// The request body of `job` with its `inputs`, for `modalities`.
pub fn request(plan: &Plan, job: &ApiJob, (anchor, reference): &(Vec<u8>, Vec<u8>), modalities: &[&str]) -> serde_json::Value {
    body((mime_of(&plan.anchor), anchor), (mime_of(&job.reference), reference), &job.prompt, &job.aspect, &plan.size, modalities)
}

/// Prints the jobs and their estimated cost; the total.
pub fn print_plan(plan: &Plan) -> f64 {
    println!("{} jobs for {} with {} at {}:", plan.jobs.len(), plan.pack, plan.model, plan.size);
    let mut sum = 0.0;
    for job in &plan.jobs {
        let cost = estimate(&job.prompt, &plan.size);
        sum += cost;
        println!("  {:<6} {:<5} {:<28} ~{}", if job.sheet { "sheet" } else { "single" }, job.aspect, job.id, usd(cost));
    }
    println!("estimated cost: ~{} (1 image each; input ~1,120 tokens per image plus the prompt)", usd(sum));
    sum
}
