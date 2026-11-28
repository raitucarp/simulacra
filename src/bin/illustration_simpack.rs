//! `illustration-simpack` (WS5): builds the downloadable `.simpack` of a processed pack and prints
//! its `assets/packs/downloadable.json` entry.
//!
//! `cargo run --features codegen --bin illustration-simpack -- <pack> [--src DIR] [--out DIR]`

fn main() -> std::process::ExitCode {
    simulacra::illustration_tools::simpack::main(std::env::args().skip(1))
}
