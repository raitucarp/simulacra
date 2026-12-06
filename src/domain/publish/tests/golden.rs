//! Golden output: HTML, Markdown, JSON and CSV compared byte for byte with the files under
//! `golden/`. After a deliberate change, run with `PUBLISH_BLESS=1` to write them again.

use super::book_unpinned;
use crate::domain::publish::format::FormatKey;
use crate::domain::publish::writers::write;

const DIR: &str = "src/domain/publish/tests/golden";

fn check(format: FormatKey, name: &str, expected: &str) {
    let files = write(&book_unpinned(), format);
    let actual = files[0].as_text().expect("text");
    assert_eq!(files[0].path, format!("small-rooms.{}", format.extension()));
    if std::env::var_os("PUBLISH_BLESS").is_some() {
        std::fs::write(format!("{DIR}/{name}"), actual).expect("blessed");
        return;
    }
    assert_eq!(actual, expected.replace("\r\n", "\n"), "{name} differs (PUBLISH_BLESS=1 writes it again)");
}

#[test]
fn html_matches_its_golden_file() {
    check(FormatKey::Html, "book.html", include_str!("golden/book.html"));
}

#[test]
fn markdown_matches_its_golden_file() {
    check(FormatKey::Markdown, "book.md", include_str!("golden/book.md"));
}

#[test]
fn json_matches_its_golden_file() {
    check(FormatKey::Json, "book.json", include_str!("golden/book.json"));
}

#[test]
fn csv_matches_its_golden_file() {
    check(FormatKey::Csv, "book.csv", include_str!("golden/book.csv"));
}
