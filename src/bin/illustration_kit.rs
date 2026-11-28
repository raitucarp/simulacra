//! `illustration-kit` (WS5): the kit for generating a pack in Google Flow by hand: a checklist
//! page (`tools/illustrations/kit/<pack>.html`) and the filing of downloads into the inbox.
//!
//! `cargo run --features codegen --bin illustration-kit -- page <pack>` / `-- file <pack> [--from DIR] [--as ID]`

fn main() -> std::process::ExitCode {
    simulacra::illustration_tools::kit::cli::main(std::env::args().skip(1))
}
