//! The command line of `docs-capture`.

use super::app::default_binary;
use super::check::problems;
use super::compare::{folder, Comparer};
use super::publish::{Publisher, DARK, LIGHT};
use super::runner::{run, Output, Run, Summary};
use super::shot::{load, Purpose, Shot};
use super::{DUMPS_DIR, IMAGES_DIR, MANIFEST, REVIEW_DIR, SHOTS_DIR};
use crate::illustration_tools::args::Args;
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "docs-capture [--theme light|dark|both] [--only ID]... [ID]... [--set docs|check|all] [--out DIR] [--compare] [--list] [--app PATH] [--shots DIR] [--keep]

Runs the shots of docs/capture/shots in the background and publishes their pictures. With --out
everything goes into DIR instead; --compare changes nothing and writes a report of what differs.";
const SWITCHES: &[&str] = &["compare", "list", "keep", "help"];
const OPTIONS: &[&str] = &["theme", "only", "set", "out", "app", "shots"];

/// Runs `args`.
pub fn main(args: impl IntoIterator<Item = String>) -> ExitCode {
    match Args::parse(args, SWITCHES, OPTIONS).and_then(|args| dispatch(&args)) {
        Ok(code) => code,
        Err(err) => {
            eprintln!("docs-capture: {err}");
            ExitCode::FAILURE
        }
    }
}

fn dispatch(args: &Args) -> Result<ExitCode, String> {
    if args.has("help") {
        println!("{USAGE}");
        return Ok(ExitCode::SUCCESS);
    }
    let all = load(&args.path("shots").unwrap_or_else(|| PathBuf::from(SHOTS_DIR)))?;
    let shots = chosen(args, all)?;
    if args.has("list") {
        shots.iter().for_each(|shot| println!("{:32} {:6} {}", shot.id, shot.fixture(), shot.subject));
        return Ok(ExitCode::SUCCESS);
    }
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|err| err.to_string())?;
    let summary = runtime.block_on(run(plan(args)?, &shots)).map_err(|err| err.to_string())?;
    Ok(report(&summary))
}

/// The sound shots `args` ask for.
fn chosen(args: &Args, all: Vec<Shot>) -> Result<Vec<Shot>, String> {
    let found = problems(&all);
    if !found.is_empty() {
        return Err(format!("the shot lists are not sound:\n{}", found.join("\n")));
    }
    let only: Vec<String> = args.values("only").into_iter().chain(args.positional.iter().cloned()).collect();
    if let Some(unknown) = only.iter().find(|id| !all.iter().any(|shot| shot.id == **id)) {
        return Err(format!("no shot `{unknown}` (--list names them)"));
    }
    let set = args.value("set").unwrap_or("docs");
    let in_set = |shot: &Shot| match set {
        "all" => true,
        "check" => shot.purpose == Purpose::Check,
        _ => shot.purpose == Purpose::Docs,
    };
    if !["docs", "check", "all"].contains(&set) {
        return Err(format!("--set is docs, check or all, not `{set}`"));
    }
    if args.path("out").is_none() && only.is_empty() && set != "docs" && !args.has("compare") {
        return Err("pictures of the check set are not published: give --out".into());
    }
    Ok(all.into_iter().filter(|shot| if only.is_empty() { in_set(shot) } else { only.contains(&shot.id) }).collect())
}

/// Where everything goes.
fn plan(args: &Args) -> Result<Run, String> {
    let themes = match args.value("theme").unwrap_or("both") {
        "dark" => vec![DARK],
        "light" => vec![LIGHT],
        "both" => vec![DARK, LIGHT],
        other => return Err(format!("--theme is light, dark or both, not `{other}`")),
    };
    let out = args.path("out");
    let (images, manifest, dumps, review) = match &out {
        Some(dir) => (dir.clone(), dir.join("manifest.json"), dir.join("dumps"), dir.join("review")),
        None => (PathBuf::from(IMAGES_DIR), PathBuf::from(MANIFEST), PathBuf::from(DUMPS_DIR), PathBuf::from(REVIEW_DIR)),
    };
    let output = if args.has("compare") { Output::Compare(Comparer::new(images, dumps, folder(&review))) } else { Output::Publish(Publisher::new(images, manifest, dumps)?) };
    let binary = args.path("app").unwrap_or_else(default_binary);
    Ok(Run { binary, themes, output, sheets: review, keep_profile: args.has("keep") })
}

fn report(summary: &Summary) -> ExitCode {
    summary.written.iter().for_each(|path| println!("wrote {}", path.display()));
    println!("{} pictures, {} failed shots", summary.pictures, summary.failures.len());
    summary.failures.iter().for_each(|failure| println!("  {failure}"));
    if summary.failures.is_empty() { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}
