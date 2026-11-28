//! `illustration-kit page <pack> [--catalog FILE]` writes `tools/illustrations/kit/<pack>.html`;
//! `illustration-kit file <pack> [--from DIR] [--as ID]` files the new downloads (default: the
//! Downloads folder) into `inbox/<pack>/`. Exits 1 when a download did not fit.

use super::{downloads_since, file_as, file_in_order, kit_jobs, render_page, Filing, KitJob, Ledger, PageContext};
use crate::illustration_tools::args::Args;
use crate::illustration_tools::catalog::Catalog;
use crate::illustration_tools::jsonio::write_text;
use crate::illustration_tools::paths::{self, PACK_IDS};
use std::process::ExitCode;

const USAGE: &str = "usage: illustration-kit page <pack> [--catalog FILE] | illustration-kit file <pack> [--from DIR] [--as ID]";

/// Runs the command.
pub fn main(args: impl IntoIterator<Item = String>) -> ExitCode {
    match execute(args) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(message) => {
            eprintln!("illustration-kit: {message}");
            ExitCode::FAILURE
        }
    }
}

/// The jobs of `pack` from the catalog at `catalog`.
fn jobs_of(pack: &str, args: &Args) -> Result<Vec<KitJob>, String> {
    let catalog = Catalog::load(&args.path("catalog").unwrap_or_else(paths::catalog_file))?;
    kit_jobs(&catalog, pack, &paths::sheets_dir().join(pack), &paths::refs_magenta_dir(), &paths::inbox_dir().join(pack))
}

fn execute(args: impl IntoIterator<Item = String>) -> Result<bool, String> {
    let args = Args::parse(args, &[], &["catalog", "from", "as"])?;
    let (command, pack) = match args.positional.as_slice() {
        [command, pack] if PACK_IDS.contains(&pack.as_str()) => (command.as_str(), pack.as_str()),
        _ => return Err(USAGE.into()),
    };
    match command {
        "page" => page(pack, &args).map(|()| true),
        "file" => file(pack, &args),
        _ => Err(USAGE.into()),
    }
}

/// Writes the page and starts the pack's ledger.
fn page(pack: &str, args: &Args) -> Result<(), String> {
    let jobs = jobs_of(pack, args)?;
    let (kit, repo) = (paths::kit_dir(), paths::repo_root());
    let anchor = paths::anchors_dir().join(format!("{pack}-1.jpg"));
    let html = render_page(&PageContext { pack, page_dir: &kit, repo: &repo, anchor: &anchor }, &jobs);
    let out = kit.join(format!("{pack}.html"));
    write_text(&out, &html)?;
    Ledger::start(&Ledger::path(&kit, pack))?;
    let done = jobs.iter().filter(|job| job.done).count();
    println!("kit: {} to do, {done} done; open {}", jobs.len() - done, out.display());
    Ok(())
}

/// Files the downloads made since the last filing; false when one did not fit.
fn file(pack: &str, args: &Args) -> Result<bool, String> {
    let ledger_path = Ledger::path(&paths::kit_dir(), pack);
    let mut ledger = Ledger::load(&ledger_path)?.ok_or_else(|| format!("no {} yet: run `illustration-kit page {pack}` first (filing takes the downloads made after it)", ledger_path.display()))?;
    let from = args.path("from").or_else(paths::downloads_dir).ok_or("no Downloads folder: pass --from DIR")?;
    let jobs = jobs_of(pack, args)?;
    let downloads = downloads_since(&from, ledger.since);
    let inbox = paths::inbox_dir().join(pack);
    let filing = match args.value("as") {
        Some(id) => file_as(&jobs, &downloads, &inbox, &mut ledger, id)?,
        None => file_in_order(&jobs, &downloads, &inbox, &mut ledger)?,
    };
    ledger.save(&ledger_path)?;
    report(&filing, &from);
    Ok(filing.misfit.is_none())
}

/// What was filed, what did not fit and what is left.
fn report(filing: &Filing, from: &std::path::Path) {
    for (download, job, to) in &filing.filed {
        println!("filed {} as {job} -> {}", download.file_name().unwrap_or_default().to_string_lossy(), to.display());
    }
    if let Some(misfit) = &filing.misfit {
        println!("stopped: {misfit}");
    }
    let left: Vec<String> = filing.left.iter().map(|p| p.file_name().unwrap_or_default().to_string_lossy().into_owned()).collect();
    if !left.is_empty() {
        println!("not filed (still in {}): {}", from.display(), left.join(", "));
    }
    println!("{} filed, {} left", filing.filed.len(), left.len());
}
