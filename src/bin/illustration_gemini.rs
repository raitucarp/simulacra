//! `illustration-gemini` (WS5): generates sheets and singles of a pack through the Gemini API
//! (key from `GEMINI_API_KEY`), after showing the estimated cost and asking.
//!
//! `cargo run --features codegen --bin illustration-gemini -- <pack> <sheet-id|key>... [--size 1K|2K|4K] [--model M] [--dry-run] [--yes]`

fn main() -> std::process::ExitCode {
    simulacra::illustration_tools::gemini::cli::main(std::env::args().skip(1))
}
