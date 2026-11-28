//! The summary of a run: `<pack>: N written, M not, K in pack.json (<dir>)` and one
//! `REGENERATE <key> [row r, cell c]: reasons` line per key that was not written.

use super::{Context, Status};

/// The summary lines of `ctx`'s run.
pub fn summary(ctx: &Context) -> Vec<String> {
    let (passed, bad) = ctx.counts();
    let mut lines = vec![format!("{}: {passed} written, {bad} not, {} in pack.json ({})", ctx.pack, ctx.pack_dir.coverage.len(), ctx.pack_dir.root.display())];
    for result in ctx.results.iter().filter(|r| r.status != Status::Pass) {
        let place = result.cell.as_ref().map(|cell| format!(" [{cell}]")).unwrap_or_default();
        lines.push(format!("  REGENERATE {}{place}: {}", result.key, result.reasons.join("; ")));
    }
    lines
}

/// Prints the summary; true when anything was not written.
pub fn report(ctx: &Context) -> bool {
    summary(ctx).iter().for_each(|line| println!("{line}"));
    ctx.counts().1 > 0
}
