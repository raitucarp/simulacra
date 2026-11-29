//! `docs-capture` (WS2): runs the documentation's screenshot lists against the app in the
//! background, through its developer API, and publishes the pictures.
//!
//! `cargo run --features codegen --bin docs-capture -- --theme both [--only ID] [--compare]`
//! (build the app first: `cargo build`; see docs/capture/README.md).

fn main() -> std::process::ExitCode {
    simulacra::docs_capture::cli::main(std::env::args().skip(1))
}
