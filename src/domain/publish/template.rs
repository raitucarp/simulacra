//! The templates a publication can take, and what each changes in the writers.

use crate::domain::document::keyed::keyed_enum;

keyed_enum! {
    /// How a publication looks. Stored by key: never rename one.
    TemplateKey {
        Essay => "essay",
        Zine => "zine",
        Book => "book",
        Newsletter => "newsletter",
        ThreadDigest => "thread_digest",
        Anthology => "anthology",
    }
}

impl Default for TemplateKey {
    fn default() -> Self {
        Self::Essay
    }
}

/// What a template changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Style {
    /// Serif body text (a bookish face) instead of sans.
    pub serif: bool,
    /// A table of contents before the first entry.
    pub contents: bool,
    /// Each entry's author under its title (anthologies, digests).
    pub bylines: bool,
    /// Each entry's date under its title (newsletters, digests).
    pub dates: bool,
    /// Outline numbers before headings.
    pub numbered: bool,
    /// The accent colour of headings and rules, as CSS hex.
    pub accent: &'static str,
    /// The measure of a line of body text, in `ch`.
    pub measure: u8,
}

impl TemplateKey {
    pub const fn style(self) -> Style {
        let base = Style { serif: true, contents: false, bylines: false, dates: false, numbered: false, accent: "#3f51b5", measure: 66 };
        match self {
            Self::Essay => base,
            Self::Zine => Style { serif: false, accent: "#e4572e", measure: 48, ..base },
            Self::Book => Style { contents: true, numbered: true, accent: "#6d4c41", ..base },
            Self::Newsletter => Style { serif: false, dates: true, accent: "#00897b", measure: 60, ..base },
            Self::ThreadDigest => Style { serif: false, bylines: true, dates: true, accent: "#5e35b1", measure: 58, ..base },
            Self::Anthology => Style { contents: true, bylines: true, accent: "#ad1457", ..base },
        }
    }
}
