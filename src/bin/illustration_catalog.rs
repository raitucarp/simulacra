//! `illustration-catalog` (WS5): builds `tools/illustrations/catalog.json`, one entry per Classic
//! illustration key with its canvas, batch, sheet id, subject and the prompt of every pack.
//!
//! `cargo run --features codegen --bin illustration-catalog -- [--assets DIR] [--subjects FILE] [--styles DIR] [--locale FILE] [--out FILE]`

fn main() -> std::process::ExitCode {
    simulacra::illustration_tools::catalog::cli::main(std::env::args().skip(1))
}
