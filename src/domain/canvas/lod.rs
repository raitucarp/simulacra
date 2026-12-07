//! Level of detail: how much of a card shows at a zoom. Far out a card is a coloured block,
//! then its title, then a few lines, and close in the whole post.

/// What a card shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Detail {
    /// A coloured block, no text.
    Block,
    /// The title line.
    Title,
    /// Title, author and the first lines.
    Summary,
    /// The whole post.
    Full,
}

/// Screen pixels per board unit below which a card is only a block.
pub const BLOCK_BELOW: f32 = 0.3;
/// Below this a card shows its title only.
pub const TITLE_BELOW: f32 = 0.6;
/// Below this a card shows a summary; at or above it, the whole post.
pub const SUMMARY_BELOW: f32 = 1.25;

impl Detail {
    /// The detail of a card at `scale` (screen pixels per board unit); a collapsed card never
    /// shows more than its title.
    pub fn at(scale: f32, collapsed: bool) -> Self {
        let detail = if scale < BLOCK_BELOW {
            Self::Block
        } else if scale < TITLE_BELOW {
            Self::Title
        } else if scale < SUMMARY_BELOW {
            Self::Summary
        } else {
            Self::Full
        };
        if collapsed { detail.min(Self::Title) } else { detail }
    }

    /// Whether the author's avatar and the kind badge show.
    pub fn shows_byline(self) -> bool {
        self >= Self::Summary
    }

    /// Whether any text shows.
    pub fn shows_text(self) -> bool {
        self >= Self::Title
    }

    /// Lines of the post's body shown (`None`: all of it).
    pub fn body_lines(self) -> Option<usize> {
        match self {
            Self::Block | Self::Title => Some(0),
            Self::Summary => Some(3),
            Self::Full => None,
        }
    }
}
