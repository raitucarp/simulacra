//! Journey privacy guard (WS4, `docs/decisions/G1-journey.md`): the Journey's events come
//! from the journal and focus too, so nothing that feeds the stream, the semantic index,
//! Insights, search or agents may read them.

use std::fs;
use std::path::{Path, PathBuf};

/// What reads a journey or its tables.
const FORBIDDEN: &[&str] = &["domain::journey", "load_journey", "journey_events", "pomodoro_cycles", "JourneyRows", ".journey.journey"];
/// Trees and files that must never do so.
const CLOSED: &[&str] = &[
    "src/agent", "src/runner", "src/state", "src/domain/insights", "src/domain/embedding", "src/domain/recommend", "src/domain/search_query",
    "src/domain/data", "src/ui/features/feed", "src/ui/features/insights", "src/ui/features/search", "src/ui/features/semantic",
    "src/ui/features/command_palette", "src/ui/features/shell/handlers/simulation.rs", "src/ui/features/shell/handlers/simulation_job.rs",
    "src/ui/features/shell/handlers/insights.rs", "src/ui/features/shell/handlers/semantic_index.rs", "src/ui/features/shell/handlers/data_export.rs",
    "src/devapi",
];
/// The one reader in a closed tree: the test that the demo set holds its (made-up) cycles. The
/// fixtures themselves only write them, into a database of their own.
const READS_DEMO_DATA: (&str, &str) = ("src/devapi/fixtures/tests.rs", "load_journey");

fn rust_files(path: &Path, out: &mut Vec<PathBuf>) {
    if path.is_file() {
        out.push(path.to_path_buf());
        return;
    }
    for entry in fs::read_dir(path).unwrap_or_else(|_| panic!("missing {}", path.display())).flatten() {
        let path = entry.path();
        if path.is_dir() || path.extension().is_some_and(|ext| ext == "rs") {
            rust_files(&path, out);
        }
    }
}

#[test]
fn nothing_public_reads_the_journey() {
    let mut files = Vec::new();
    CLOSED.iter().for_each(|path| rust_files(Path::new(path), &mut files));
    assert!(files.len() > 100, "only {} files", files.len());
    let mut found = Vec::new();
    for file in files {
        let source = fs::read_to_string(&file).expect("a source file");
        let demo = file == Path::new(READS_DEMO_DATA.0);
        found.extend(FORBIDDEN.iter().filter(|word| source.contains(**word) && !(demo && **word == READS_DEMO_DATA.1)).map(|word| format!("{}: {word}", file.display())));
    }
    assert!(found.is_empty(), "the Journey leaks into:\n{}", found.join("\n"));
}

#[test]
fn the_tables_hold_no_text_of_posts_or_entries() {
    let schema = fs::read_to_string("src/storage/db/journey_schema.rs").expect("the schema");
    let events = schema.split("journey_events (").nth(1).and_then(|rest| rest.split(");").next()).expect("the events table");
    for column in ["content", "body", "text ", "title"] {
        assert!(!events.contains(column), "journey_events has a {column} column");
    }
}
