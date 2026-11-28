//! A pack's prompt templates: the ```` ```prompt ```` and ```` ```sheet-prompt ```` blocks of its
//! style guide, `styles/<pack>.md` (built-in placeholders when a block is missing).

use super::defaults::{PLACEHOLDER_PROMPT, PLACEHOLDER_SHEET};
use super::Templates;
use crate::illustration_tools::pystr::strip;
use std::path::Path;

/// The templates of `pack`, read from `<styles>/<pack>.md`.
pub fn extract_templates(styles: &Path, pack: &str) -> Templates {
    let text = std::fs::read_to_string(styles.join(format!("{pack}.md"))).unwrap_or_default();
    let prompt = fenced(&text, "prompt");
    let sheet = fenced(&text, "sheet-prompt");
    let placeholder = prompt.is_none() || sheet.is_none();
    let or_placeholder = |found: Option<String>, fallback: &str| found.filter(|t| !t.is_empty()).unwrap_or_else(|| fallback.replace("{pack}", pack));
    Templates { prompt: or_placeholder(prompt, PLACEHOLDER_PROMPT), sheet_prompt: or_placeholder(sheet, PLACEHOLDER_SHEET), placeholder }
}

/// The stripped body of the first fenced block whose info string is `info`: an opening line
/// "```info" (trailing spaces allowed) and a later line starting with "```".
pub fn fenced(text: &str, info: &str) -> Option<String> {
    let opening = format!("```{info}");
    let line_starts = std::iter::once(0).chain(text.match_indices('\n').map(|(at, _)| at + 1));
    for start in line_starts {
        let Some(rest) = text[start..].strip_prefix(&opening) else { continue };
        let rest = rest.trim_start_matches([' ', '\t']);
        let rest = rest.strip_prefix('\r').unwrap_or(rest);
        let Some(body) = rest.strip_prefix('\n') else { continue };
        let Some(close) = body.find("\n```") else { continue };
        let end = if close > 0 && body.as_bytes()[close - 1] == b'\r' { close - 1 } else { close };
        return Some(strip(&body[..end]).to_string());
    }
    None
}

/// `template` with each `{name}` replaced by its value, in the order given.
pub fn fill(template: &str, values: &[(&str, String)]) -> String {
    values.iter().fold(template.to_string(), |text, (name, value)| text.replace(&format!("{{{name}}}"), value))
}
