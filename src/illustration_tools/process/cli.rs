//! `illustration-process <pack> [--key K]... [--sheet ID]... [--all] [--check] [--force]
//! [--inbox DIR] [--out-root DIR] [--work DIR] [--refs DIR] [--sheets DIR] [--catalog FILE]
//! [--assets DIR] [--name N] [--pack-version V] [--description D] [--sample KEY]...`
//!
//! Exits 1 when any key was not written or (with `--check`) the pack QA failed.

use super::{build_context, inbox_items, process_sheet, process_single, report, Context, ProcessOptions};
use crate::illustration_tools::qa;
use std::process::ExitCode;

/// Runs the command.
pub fn main(args: impl IntoIterator<Item = String>) -> ExitCode {
    let outcome = ProcessOptions::parse(args).and_then(|options| execute(&options));
    match outcome {
        Ok(false) => ExitCode::SUCCESS,
        Ok(true) => ExitCode::FAILURE,
        Err(message) => {
            eprintln!("illustration-process: {message}");
            ExitCode::FAILURE
        }
    }
}

/// Processes what `options` names (and, with `all`, everything in the inbox), then saves
/// `pack.json` and the run state.
pub fn process(options: &ProcessOptions) -> Result<Context, String> {
    let mut ctx = build_context(options)?;
    let (mut keys, mut sheets) = (options.keys.clone(), options.sheets.clone());
    if options.all {
        let (found_keys, found_sheets) = inbox_items(&ctx.inbox);
        for (list, found) in [(&mut keys, found_keys), (&mut sheets, found_sheets)] {
            let new: Vec<String> = found.into_iter().filter(|name| !list.contains(name)).collect();
            list.extend(new);
        }
    }
    for key in &keys {
        process_single(&mut ctx, key);
    }
    for sheet_id in &sheets {
        process_sheet(&mut ctx, sheet_id);
    }
    ctx.pack_dir.save()?;
    ctx.state.save()?;
    Ok(ctx)
}

/// Processes, reports and (with `check`) runs the QA; true when anything failed.
pub fn execute(options: &ProcessOptions) -> Result<bool, String> {
    let ctx = process(options)?;
    let failed = report(&ctx);
    let qa_failed = options.check && qa::check(&ctx)?;
    Ok(failed || qa_failed)
}
