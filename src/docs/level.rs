//! [`Level`]: who a page is written for.

use super::rich::Inline;

/// How well a page expects its reader to know the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Beginner,
    Comfortable,
    Expert,
}

impl Level {
    pub const ALL: [Self; 3] = [Self::Beginner, Self::Comfortable, Self::Expert];

    /// The level called `name` in a page's frontmatter.
    pub fn of(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|level| level.key() == name)
    }

    pub const fn key(self) -> &'static str {
        match self {
            Self::Beginner => "beginner",
            Self::Comfortable => "comfortable",
            Self::Expert => "expert",
        }
    }

    /// Locale key of its name.
    pub const fn title_key(self) -> &'static str {
        match self {
            Self::Beginner => "docs.level.beginner",
            Self::Comfortable => "docs.level.comfortable",
            Self::Expert => "docs.level.expert",
        }
    }

    /// The mark of the level called `name`, in running text.
    pub fn badge(name: Option<String>) -> Inline {
        let level = name.and_then(|name| Self::of(&name));
        Inline::Label(vec![Inline::Text(level.map(Self::name).unwrap_or_default().to_string())])
    }

    /// Its name on the site, for the levels a page names in its text.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Beginner => "Beginner",
            Self::Comfortable => "Comfortable",
            Self::Expert => "Expert",
        }
    }
}
