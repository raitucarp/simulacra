//! [`Rich`]: a run of styled text as one string with its styled ranges, boxes (labels, code,
//! key caps) and links, ready to be shaped as one piece; built from the [`Inline`] tree the
//! inline parser makes.

use std::ops::Range;

/// The space at both ends of a box, and between the keys of a chord: narrow, and never a place
/// to break the line.
const PAD: char = '\u{202F}';
/// Pads at each end of a label (the text face's are narrower than the mono face's).
const LABEL_PADS: usize = 2;
const SPACE: char = ' ';
const NO_BREAK_SPACE: char = '\u{00A0}';
/// Boxes up to this many characters stay on one line.
const MAX_UNBROKEN_BOX: usize = 28;

/// Parsed inline content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Inline {
    Text(String),
    Strong(Vec<Inline>),
    Emphasis(Vec<Inline>),
    Strike(Vec<Inline>),
    Code(String),
    Link { href: String, children: Vec<Inline> },
    /// A label exactly as it appears in the app (`<UiLabel>`).
    Label(Vec<Inline>),
    /// Key caps pressed together (`<Kbd>`, `<Shortcut>`).
    Keys(Vec<String>),
    Image { src: String, alt: String },
    Break,
}

/// How a range of text is set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RichStyle {
    pub bold: bool,
    pub italic: bool,
    pub strike: bool,
    pub link: bool,
    pub boxed: Option<BoxKind>,
}

/// What a boxed range is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoxKind {
    Code,
    Label,
    Key,
}

/// A styled range (spans never overlap and are in order).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RichSpan {
    pub range: Range<usize>,
    pub style: RichStyle,
}

/// A link: the range it covers, where it leads, and its number within the page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RichLink {
    pub range: Range<usize>,
    pub href: String,
    pub number: usize,
}

/// Styled text.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Rich {
    pub text: String,
    pub spans: Vec<RichSpan>,
    pub boxes: Vec<(Range<usize>, BoxKind)>,
    pub links: Vec<RichLink>,
}

impl Rich {
    /// The styled text of `inlines`.
    pub fn of(inlines: &[Inline]) -> Self {
        let mut rich = Self::default();
        rich.extend(inlines, RichStyle::default());
        rich
    }

    /// Unstyled text.
    pub fn unstyled(text: impl Into<String>) -> Self {
        Self { text: text.into(), ..Self::default() }
    }

    /// The text as read, without the spacing of its boxes.
    pub fn plain(&self) -> String {
        self.text.chars().filter(|c| *c != PAD).map(|c| if c == NO_BREAK_SPACE { SPACE } else { c }).collect()
    }

    pub fn is_empty(&self) -> bool {
        self.text.trim().is_empty()
    }

    fn extend(&mut self, inlines: &[Inline], style: RichStyle) {
        for inline in inlines {
            match inline {
                Inline::Text(text) => self.push(text, style),
                Inline::Strong(children) => self.extend(children, RichStyle { bold: true, ..style }),
                Inline::Emphasis(children) => self.extend(children, RichStyle { italic: true, ..style }),
                Inline::Strike(children) => self.extend(children, RichStyle { strike: true, ..style }),
                Inline::Code(code) => self.push_box(BoxKind::Code, &[Inline::Text(code.clone())], style),
                Inline::Label(children) => self.push_box(BoxKind::Label, children, style),
                Inline::Keys(keys) => self.push_keys(keys, style),
                Inline::Link { href, children } => self.push_link(href, children, style),
                Inline::Image { alt, .. } => self.push(alt, style),
                Inline::Break => self.text.push('\n'),
            }
        }
    }

    fn push(&mut self, text: &str, style: RichStyle) {
        let start = self.text.len();
        self.text.push_str(text);
        if style != RichStyle::default() && self.text.len() > start {
            self.spans.push(RichSpan { range: start..self.text.len(), style });
        }
    }

    /// `children` between no-break pads; short boxes also keep their words together.
    fn push_box(&mut self, kind: BoxKind, children: &[Inline], style: RichStyle) {
        let inner = Self::of(children);
        let keep = inner.text.chars().count() <= MAX_UNBROKEN_BOX;
        let text: String = inner.text.chars().map(|c| if keep && c == SPACE { NO_BREAK_SPACE } else { c }).collect();
        let start = self.text.len();
        let pad = PAD.to_string().repeat(if kind == BoxKind::Label { LABEL_PADS } else { 1 });
        self.push(&format!("{pad}{text}{pad}"), RichStyle { boxed: Some(kind), ..style });
        self.boxes.push((start..self.text.len(), kind));
    }

    fn push_keys(&mut self, keys: &[String], style: RichStyle) {
        for (index, key) in keys.iter().enumerate() {
            if index > 0 {
                self.text.push(PAD);
            }
            self.push_box(BoxKind::Key, &[Inline::Text(key.clone())], style);
        }
    }

    fn push_link(&mut self, href: &str, children: &[Inline], style: RichStyle) {
        let start = self.text.len();
        self.extend(children, RichStyle { link: true, ..style });
        self.links.push(RichLink { range: start..self.text.len(), href: href.to_string(), number: 0 });
    }
}
