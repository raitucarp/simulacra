//! Text for the PDF's base-14 fonts: WinAnsi bytes (what the fonts cannot show becomes `?`),
//! approximate widths and word wrapping.

/// A face of the page's fonts (`/F1`..`/F4`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Face {
    Regular,
    Bold,
    Italic,
    Mono,
}

impl Face {
    pub(super) const fn resource(self) -> &'static str {
        match self {
            Self::Regular => "F1",
            Self::Bold => "F2",
            Self::Italic => "F3",
            Self::Mono => "F4",
        }
    }
}

/// The base-14 font of each face, serif or sans.
pub(super) fn base_font(face: Face, serif: bool) -> &'static str {
    match (face, serif) {
        (Face::Regular, true) => "Times-Roman",
        (Face::Bold, true) => "Times-Bold",
        (Face::Italic, true) => "Times-Italic",
        (Face::Regular, false) => "Helvetica",
        (Face::Bold, false) => "Helvetica-Bold",
        (Face::Italic, false) => "Helvetica-Oblique",
        (Face::Mono, _) => "Courier",
    }
}

/// `c` as a WinAnsi byte.
pub(super) fn win_ansi(c: char) -> u8 {
    match c {
        ' '..='~' => c as u8,
        '\u{a0}'..='\u{ff}' => c as u32 as u8,
        '€' => 0x80,
        '…' => 0x85,
        '‘' => 0x91,
        '’' => 0x92,
        '“' => 0x93,
        '”' => 0x94,
        '•' => 0x95,
        '–' => 0x96,
        '—' => 0x97,
        '\t' => b' ',
        _ => b'?',
    }
}

/// `text` as a PDF string literal of WinAnsi bytes, parentheses and backslashes escaped.
pub(super) fn literal(text: &str) -> Vec<u8> {
    let mut out = vec![b'('];
    for byte in text.chars().map(win_ansi) {
        if matches!(byte, b'(' | b')' | b'\\') {
            out.push(b'\\');
        }
        out.push(byte);
    }
    out.push(b')');
    out
}

/// The approximate width of `c`, in ems.
fn em(c: char, face: Face) -> f32 {
    if face == Face::Mono {
        return 0.6;
    }
    match c {
        ' ' => 0.25,
        'i' | 'j' | 'l' | 't' | 'f' | 'r' | '.' | ',' | ';' | ':' | '\'' | '!' | '|' | 'I' => 0.3,
        'm' | 'w' | 'M' | 'W' | '—' => 0.85,
        'A'..='Z' => 0.68,
        _ => 0.5,
    }
}

/// The width of `text` at `size` points.
pub(super) fn width(text: &str, face: Face, size: f32) -> f32 {
    text.chars().map(|c| em(c, face)).sum::<f32>() * size
}

/// `text` wrapped into lines no wider than `room` points (a word too long is cut).
pub(super) fn wrap(text: &str, face: Face, size: f32, room: f32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for paragraph in text.lines() {
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            let tried = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if width(&tried, face, size) <= room || line.is_empty() && width(word, face, size) <= room {
                line = tried;
                continue;
            }
            if !line.is_empty() {
                lines.push(std::mem::take(&mut line));
            }
            for c in word.chars() {
                if width(&format!("{line}{c}"), face, size) > room && !line.is_empty() {
                    lines.push(std::mem::take(&mut line));
                }
                line.push(c);
            }
        }
        lines.push(line);
    }
    lines
}
