//! `--batch`: sends every job of the plan as one batch at half price and keeps the batch in
//! `inbox/<pack>/_api/batch.json`. `--collect [--wait]`: reads where that batch stands and, once
//! it has succeeded, saves every image to the inbox, records its cost and sets the batch aside.

use super::batch::{job_of, jsonl_line, phase, result_lines, submitted_path, Phase, Submitted};
use super::client::Gemini;
use super::keep::Keeper;
use super::plan::{inputs, request, Plan};
use super::request::IMAGE_AND_TEXT;
use crate::illustration_tools::jsonio::{read_json, write_json};
use std::path::Path;
use std::time::Duration;

/// How long an upload or a download may take.
const BATCH_TIMEOUT: Duration = Duration::from_secs(1800);
/// How long `--wait` waits between looks.
const POLL: Duration = Duration::from_secs(120);

/// The input file of `plan`: one line per job.
pub fn input_file(plan: &Plan) -> Result<String, String> {
    let mut jsonl = String::new();
    for job in &plan.jobs {
        jsonl.push_str(&jsonl_line(&job.id, &request(plan, job, &inputs(plan, job)?, &IMAGE_AND_TEXT)));
        jsonl.push('\n');
    }
    Ok(jsonl)
}

/// Uploads the plan's jobs and starts the batch.
pub fn submit(plan: &Plan) -> Result<(), String> {
    let saved = submitted_path(&plan.inbox);
    if saved.is_file() {
        return Err(format!("a batch is still waiting in {} (run --collect first)", saved.display()));
    }
    let jsonl = input_file(plan)?;
    let client = Gemini::with_timeout(&plan.model, BATCH_TIMEOUT)?;
    let display = format!("simulacra-{}-{}", plan.pack, jiff::Timestamp::now().as_second());
    println!("uploading {:.1} MB of requests", jsonl.len() as f64 / 1e6);
    let file = client.upload(jsonl.into_bytes(), &display)?;
    let name = client.create_batch(&plan.model, &file, &display)?;
    println!("submitted {} jobs as {name}", plan.jobs.len());
    let jobs = plan.jobs.iter().map(|job| (job.id.clone(), job.prompt.clone())).collect();
    let submitted = Submitted { name, model: plan.model.clone(), size: plan.size.clone(), jobs, at: jiff::Timestamp::now().to_string() };
    write_json(&saved, &submitted)?;
    println!("collect the images with: illustration-gemini {} --collect [--wait]", plan.pack);
    Ok(())
}

/// Saves every result of `text` (the responses file of `submitted`) into `inbox`.
pub fn save_results(inbox: &Path, submitted: &Submitted, text: &str) {
    let keeper = Keeper { inbox, model: &submitted.model, size: &submitted.size, batch: true };
    for (index, (key, reply)) in result_lines(text).into_iter().enumerate() {
        match job_of(key.as_deref(), index, &submitted.jobs) {
            Some((id, prompt)) => println!("{}", keeper.keep(&id, &prompt, reply)),
            None => println!("  result {index}: no job matches it"),
        }
    }
}

/// Collects the batch waiting for the pack at `inbox` (waiting for it with `wait`).
pub fn collect(inbox: &Path, wait: bool) -> Result<(), String> {
    let saved = submitted_path(inbox);
    let submitted: Submitted = read_json(&saved)?.ok_or_else(|| format!("no batch is waiting ({} is missing)", saved.display()))?;
    let client = Gemini::with_timeout(&submitted.model, BATCH_TIMEOUT)?;
    let file = loop {
        match phase(&client.batch(&submitted.name)?) {
            Phase::Succeeded(file) => break file,
            Phase::Ended(why) => return Err(format!("{}: {why} ({} kept; delete it to submit again)", submitted.name, saved.display())),
            Phase::Waiting(state) if wait => {
                println!("{}: {state} at {}", submitted.name, jiff::Timestamp::now());
                std::thread::sleep(POLL);
            }
            Phase::Waiting(state) => {
                println!("{}: {state}; collect again later", submitted.name);
                return Ok(());
            }
        }
    };
    let text = client.download(&file)?;
    let stem = submitted.name.replace('/', "-");
    let api = saved.parent().unwrap_or(inbox);
    std::fs::write(api.join(format!("{stem}-results.jsonl")), &text).map_err(|e| format!("keeping the results: {e}"))?;
    save_results(inbox, &submitted, &text);
    std::fs::rename(&saved, api.join(format!("{stem}.json"))).map_err(|e| format!("setting {} aside: {e}", saved.display()))
}
