//! Lines, indentation, code fences and code spans: what every part of the parser shares.

/// The line starting at `pos` (without its line end) and where the next one starts.
pub fn line_at(src: &str, pos: usize) -> (&str, usize) {
    match src[pos..].find('\n') {
        Some(len) => (&src[pos..pos + len], pos + len + 1),
        None => (&src[pos..], src.len()),
    }
}

/// Spaces at the start of `line`.
pub fn indent_of(line: &str) -> usize {
    line.len() - line.trim_start_matches(' ').len()
}

/// `text` with up to `by` spaces taken off the start of every line.
pub fn dedent_by(text: &str, by: usize) -> String {
    text.lines().map(|line| &line[indent_of(line).min(by)..]).collect::<Vec<_>>().join("\n")
}

/// `text` without the indentation its non-blank lines share.
pub fn dedent(text: &str) -> String {
    let shared = text.lines().filter(|line| !line.trim().is_empty()).map(indent_of).min().unwrap_or(0);
    dedent_by(text, shared)
}

/// An opened code fence: its character run and language tag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fence {
    marker: char,
    len: usize,
    indent: usize,
    pub lang: Option<String>,
}

/// Shortest run opening a fence.
const FENCE_LEN: usize = 3;

impl Fence {
    /// The fence `line` opens.
    pub fn open(line: &str) -> Option<Self> {
        let body = line.trim_start_matches(' ');
        let marker = body.chars().next().filter(|c| matches!(c, '`' | '~'))?;
        let len = body.chars().take_while(|c| *c == marker).count();
        let info = body[len..].trim();
        if len < FENCE_LEN || (marker == '`' && info.contains('`')) {
            return None;
        }
        let lang = info.split_whitespace().next().map(str::to_string);
        Some(Self { marker, len, indent: indent_of(line), lang })
    }

    fn closed_by(&self, line: &str) -> bool {
        let body = line.trim();
        body.chars().count() >= self.len && body.chars().all(|c| c == self.marker)
    }

    /// Position after the fence opened on the line at `pos`.
    pub fn end(&self, src: &str, pos: usize) -> usize {
        self.read(src, pos).1
    }

    /// The code of the fence opened on the line at `pos`, and the position after it.
    pub fn read(&self, src: &str, pos: usize) -> (String, usize) {
        let mut lines = Vec::new();
        let mut at = line_at(src, pos).1;
        while at < src.len() {
            let (line, next) = line_at(src, at);
            at = next;
            if self.closed_by(line) {
                break;
            }
            lines.push(&line[indent_of(line).min(self.indent)..]);
        }
        (lines.join("\n"), at)
    }
}

/// Length of the run of backticks at the start of `text`.
fn ticks(text: &str) -> usize {
    text.bytes().take_while(|b| *b == b'`').count()
}

/// The code of the span opened by the backticks at `at`, and the position after it; `None`
/// when the run is never closed by one as long.
pub fn code_span(src: &str, at: usize) -> Option<(String, usize)> {
    let run = ticks(&src[at..]);
    let start = at + run;
    let mut pos = start;
    while let Some(next) = src[pos..].find('`').map(|offset| pos + offset) {
        let found = ticks(&src[next..]);
        if found == run {
            return Some((trim_span(&src[start..next]), next + found));
        }
        pos = next + found;
    }
    None
}

/// One space taken off both ends of a span that has one at both and is not all spaces.
fn trim_span(code: &str) -> String {
    let code = code.replace('\n', " ");
    match code.strip_prefix(' ').and_then(|rest| rest.strip_suffix(' ')) {
        Some(inner) if !code.trim().is_empty() => inner.to_string(),
        _ => code,
    }
}

/// Position after the code span at `at`, or after its backticks when it is never closed.
pub fn skip_code_span(src: &str, at: usize) -> usize {
    code_span(src, at).map_or_else(|| at + ticks(&src[at..]), |(_, end)| end)
}
