//! `illustration-gemini <pack> (<sheet-id|key>… | --plan dense [--group G] [--limit N]) [--size 1K|2K|4K]
//! [--model M] [--batch] [--dry-run] [--yes]` and `illustration-gemini <pack> --collect [--wait]`:
//! prints the jobs and their estimated cost, asks before spending (unless `--yes`), then
//! generates each and saves the image to `inbox/<pack>/<id>.<ext>` for `illustration-process`.
//! With `--batch` the jobs go as one batch at half price, saved later by `--collect`.

use super::batch_cli::{collect, submit};
use super::batch_client::ROOT;
use super::client::{Gemini, KEY_ENV};
use super::cost::{usd, BATCH_SHARE};
use super::jobs::ApiJob;
use super::keep::Keeper;
use super::plan::{inputs, plan, print_plan, request, Plan, USAGE};
use super::request::{elided, endpoint, IMAGE_AND_TEXT, IMAGE_ONLY, KEY_HEADER};
use crate::illustration_tools::args::Args;
use crate::illustration_tools::paths::{self, PACK_IDS};
use std::io::{BufRead, Write};
use std::process::ExitCode;

/// Runs the command.
pub fn main(args: impl IntoIterator<Item = String>) -> ExitCode {
    match execute(args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("illustration-gemini: {message}");
            ExitCode::FAILURE
        }
    }
}

/// Asks `Proceed? [y/N]` on stdin.
fn confirmed() -> bool {
    print!("Proceed? [y/N] ");
    let _ = std::io::stdout().flush();
    let mut answer = String::new();
    std::io::stdin().lock().read_line(&mut answer).is_ok() && matches!(answer.trim().to_lowercase().as_str(), "y" | "yes")
}

fn execute(args: impl IntoIterator<Item = String>) -> Result<(), String> {
    let args = Args::parse(args, &["dry-run", "yes", "batch", "collect", "wait"], &["size", "model", "plan", "group", "limit"])?;
    if args.has("collect") {
        let [pack] = args.positional.as_slice() else { return Err(USAGE.into()) };
        return match PACK_IDS.contains(&pack.as_str()) {
            true => collect(&paths::inbox_dir().join(pack), args.has("wait")),
            false => Err(USAGE.into()),
        };
    }
    let plan = plan(&args)?;
    let batch = args.has("batch");
    let sum = print_plan(&plan);
    if batch {
        println!("in batch mode: ~{} (half price; results within 24 hours)", usd(sum * BATCH_SHARE));
    }
    if plan.jobs.is_empty() {
        return Ok(());
    }
    if args.has("dry-run") {
        return dry_run(&plan, batch);
    }
    let mut client = Gemini::from_env(&plan.model)?;
    if !args.has("yes") && !confirmed() {
        println!("nothing generated");
        return Ok(());
    }
    if batch {
        return submit(&plan);
    }
    plan.jobs.iter().for_each(|job| run_job(&mut client, &plan, job));
    Ok(())
}

/// Prints what would be sent, without sending it.
fn dry_run(plan: &Plan, batch: bool) -> Result<(), String> {
    let (modalities, target) = match batch {
        true => (&IMAGE_AND_TEXT[..], format!("{ROOT}/upload/v1beta/files, then {ROOT}/v1beta/models/{}:batchGenerateContent; one line per job:", plan.model)),
        false => (&IMAGE_ONLY[..], endpoint(&plan.model)),
    };
    println!("request (dry run, nothing sent): POST {target}\n  header {KEY_HEADER}: <from {KEY_ENV}, never shown>");
    let shape = elided(&request(plan, &plan.jobs[0], &inputs(plan, &plan.jobs[0])?, modalities));
    println!("{}", serde_json::to_string_pretty(&shape).map_err(|e| e.to_string())?);
    Ok(())
}

/// Generates one job, saves its image and records what it cost.
fn run_job(client: &mut Gemini, plan: &Plan, job: &ApiJob) {
    let reply = inputs(plan, job).and_then(|data| client.generate(|modalities| request(plan, job, &data, modalities)));
    let keeper = Keeper { inbox: &plan.inbox, model: &plan.model, size: &plan.size, batch: false };
    println!("{}", keeper.keep(&job.id, &job.prompt, reply));
}
