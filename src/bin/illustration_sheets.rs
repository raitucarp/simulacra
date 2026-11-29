//! `illustration-sheets` (WS5): composes the reference sprite sheets of a pack and their prompts,
//! `tools/illustrations/sheets/<pack>/<id>.{png,txt,json}`.
//!
//! `cargo run --features codegen --bin illustration-sheets -- <pack> [--group G] [--batch ID]... [--placeholder]`

fn main() -> std::process::ExitCode {
    simulacra::illustration_tools::sheets::cli::main(std::env::args().skip(1))
}
