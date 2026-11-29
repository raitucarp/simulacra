//! `illustration-gemini <pack> (<sheet-id|key>… | --plan dense [--group G] [--limit N]) [--size 1K|2K|4K]
//! [--model M] [--dry-run] [--yes]`:
//! prints the jobs and their estimated cost, asks before spending (unless `--yes`), then
//! generates each and saves the image to `inbox/<pack>/<id>.<ext>` for `illustration-process`.

use super::client::{Gemini, KEY_ENV};
use super::cost::{actual, usd};
use super::jobs::ApiJob;
use super::ledger::{append, ledger_path, record, total};
use super::plan::{inputs, plan, print_plan, request, Plan};
use super::request::{elided, endpoint, IMAGE_ONLY, KEY_HEADER};
use super::response::{ext_of, parse, Reply};
use crate::illustration_tools::args::Args;
use crate::illustration_tools::paths::join_key;
use std::io::{BufRead, Write};
use std::path::Path;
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
    let args = Args::parse(args, &["dry-run", "yes"], &["size", "model", "plan", "group", "limit"])?;
    let plan = plan(&args)?;
    print_plan(&plan);
    if plan.jobs.is_empty() {
        return Ok(());
    }
    if args.has("dry-run") {
        println!("request (dry run, nothing sent): POST {}\n  header {KEY_HEADER}: <from {KEY_ENV}, never shown>", endpoint(&plan.model));
        let shape = elided(&request(&plan, &plan.jobs[0], &inputs(&plan, &plan.jobs[0])?, &IMAGE_ONLY));
        println!("{}", serde_json::to_string_pretty(&shape).map_err(|e| e.to_string())?);
        return Ok(());
    }
    let mut client = Gemini::from_env(&plan.model)?;
    if !args.has("yes") && !confirmed() {
        println!("nothing generated");
        return Ok(());
    }
    plan.jobs.iter().for_each(|job| run_job(&mut client, &plan, job));
    Ok(())
}

/// Generates one job, saves its image and records what it cost.
fn run_job(client: &mut Gemini, plan: &Plan, job: &ApiJob) {
    let reply = inputs(plan, job).and_then(|data| client.generate(|modalities| request(plan, job, &data, modalities))).and_then(|json| parse(&json));
    let (usage, image) = match reply {
        Ok(Reply::Image { mime, bytes, usage }) => (usage, Some((mime, bytes))),
        Ok(Reply::NoImage { reason, usage }) => {
            println!("  {}: no image ({reason})", job.id);
            (usage, None)
        }
        Err(error) => return println!("  {}: {error}", job.id),
    };
    if let Some((mime, bytes)) = &image {
        let to = join_key(&plan.inbox, &format!("{}.{}", job.id, ext_of(mime)));
        let saved = std::fs::create_dir_all(to.parent().unwrap_or(Path::new("."))).and_then(|()| std::fs::write(&to, bytes));
        match saved {
            Ok(()) => println!("  {}: saved {}", job.id, to.display()),
            Err(e) => println!("  {}: cannot save {}: {e}", job.id, to.display()),
        }
    }
    let cost = actual(&usage, &job.prompt, &plan.size, image.is_some());
    let ledger = ledger_path(&plan.inbox);
    if let Err(e) = append(&ledger, &record(&job.id, &plan.model, &plan.size, &usage, cost)) {
        println!("  {}: {e}", job.id);
    }
    println!("  {}: {} (spent so far: {})", job.id, usd(cost), usd(total(&ledger)));
}
