//! `illustration-process` (WS5): keys, slices, fits and stores the images generated for a pack
//! (`tools/illustrations/inbox/<pack>/`) as WebP files and `pack.json`; `--check` runs the QA.
//!
//! `cargo run --features codegen --bin illustration-process -- <pack> [--key K]... [--sheet ID]... [--all] [--check] [--force]`

fn main() -> std::process::ExitCode {
    simulacra::illustration_tools::process::cli::main(std::env::args().skip(1))
}
