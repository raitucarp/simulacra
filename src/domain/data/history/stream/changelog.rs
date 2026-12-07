//! Changelog notes: one line, trimmed and short. An agent revising its own post ends its text
//! with a `Changelog:` line, which becomes the version's note.

/// The label an agent's revision ends with, before its changelog note.
pub const CHANGELOG_LABEL: &str = "Changelog:";
/// Most characters a changelog note keeps.
pub const NOTE_MAX_CHARS: usize = 120;

/// `note` as one short line: its first non-empty line, trimmed, at most [`NOTE_MAX_CHARS`]
/// characters (cut at a word, with an ellipsis), without surrounding quotes or markup.
pub fn clean_note(note: &str) -> String {
    let line = note.lines().map(str::trim).find(|line| !line.is_empty()).unwrap_or_default();
    let line = line.trim_matches(|c: char| c == '"' || c == '*' || c == '_' || c == '\u{201c}' || c == '\u{201d}').trim();
    if line.chars().count() <= NOTE_MAX_CHARS {
        return line.to_string();
    }
    let cut: String = line.chars().take(NOTE_MAX_CHARS - 1).collect();
    let cut = cut.rsplit_once(' ').map_or(cut.as_str(), |(head, _)| head).trim_end_matches([',', ';', ':', '.']);
    format!("{cut}\u{2026}")
}

/// Whether `line` is a changelog line, and its note.
fn changelog_line(line: &str) -> Option<&str> {
    let line = line.trim().trim_start_matches(['-', '*', '_', '>', ' ']);
    let label = line.get(..CHANGELOG_LABEL.len())?;
    label.eq_ignore_ascii_case(CHANGELOG_LABEL).then(|| &line[CHANGELOG_LABEL.len()..])
}

/// An agent's revision `text` split into the revised post and its changelog note: the last
/// `Changelog:` line is the note (empty when there is none), the rest the post.
pub fn split_changelog(text: &str) -> (String, String) {
    let lines: Vec<&str> = text.lines().collect();
    match lines.iter().rposition(|line| changelog_line(line).is_some()) {
        Some(at) => {
            let note = clean_note(changelog_line(lines[at]).unwrap_or_default());
            let body = lines.iter().enumerate().filter(|(i, _)| *i != at).map(|(_, line)| *line).collect::<Vec<_>>().join("\n");
            (body.trim().to_string(), note)
        }
        None => (text.trim().to_string(), String::new()),
    }
}
