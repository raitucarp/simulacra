//! What a documentation page is made of once parsed.

use super::rich::Rich;

/// One block of a page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    /// `level` 1 to 6; `anchor` is unique within the page.
    Heading { level: u8, anchor: String, text: Rich },
    Paragraph(Rich),
    List { ordered: Option<usize>, items: Vec<ListItem> },
    Quote(Vec<Block>),
    Table(Table),
    Code { lang: Option<String>, code: String },
    /// An image that is not a capture of the app.
    Image { src: String, alt: String },
    Rule,
    Callout { kind: CalloutKind, title: Option<String>, blocks: Vec<Block> },
    /// Numbered steps, each a list of blocks (usually headed by a heading).
    Steps(Vec<Vec<Block>>),
    Cards(Vec<Card>),
    /// Alternatives of which one shows: `(label, blocks)`.
    Tabs(Vec<(String, Vec<Block>)>),
    /// Sections that open on click: `(title, blocks)`.
    Accordions(Vec<(String, Vec<Block>)>),
    Files(Vec<FileNode>),
    Screenshot(Shot),
    ScreenshotGrid { cols: usize, shots: Vec<Shot> },
    /// An illustration of the active pack, by key (`spot/reading`).
    Illustration { key: String, alt: String, caption: Option<String> },
}

/// One item of a list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListItem {
    /// `Some` for a task item: ticked or not.
    pub task: Option<bool>,
    pub blocks: Vec<Block>,
}

/// A table; every row has as many cells as the header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Table {
    pub header: Vec<Rich>,
    pub rows: Vec<Vec<Rich>>,
}

/// The tone of a callout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CalloutKind {
    #[default]
    Info,
    Warn,
    Error,
    Success,
    Idea,
}

impl CalloutKind {
    /// The kind named by a `type` attribute (unknown names read as information).
    pub fn of(name: &str) -> Self {
        match name {
            "warn" | "warning" => Self::Warn,
            "error" | "danger" => Self::Error,
            "success" => Self::Success,
            "idea" | "tip" => Self::Idea,
            _ => Self::Info,
        }
    }
}

/// A link card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Card {
    pub title: String,
    /// Its description (the attribute, or the children).
    pub description: Rich,
    /// Where it leads, numbered like the links in text.
    pub link: Option<super::rich::RichLink>,
}

/// A file or folder of a `<Files>` listing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileNode {
    pub name: String,
    /// `Some` for a folder.
    pub children: Option<Vec<FileNode>>,
}

/// A captured image of the app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shot {
    pub id: String,
    pub alt: String,
    pub caption: Option<String>,
    pub size: Option<ShotSize>,
}

/// How wide a capture is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShotSize {
    /// Whole windows.
    Full,
    /// Panels and dialogs.
    Medium,
    /// Single controls.
    Small,
}

impl ShotSize {
    /// The size named by a `size` attribute.
    pub fn of(name: &str) -> Option<Self> {
        match name {
            "full" => Some(Self::Full),
            "md" => Some(Self::Medium),
            "sm" => Some(Self::Small),
            _ => None,
        }
    }
}

impl Block {
    /// The block lists inside this block, in reading order.
    pub fn children_mut(&mut self) -> Vec<&mut Vec<Block>> {
        match self {
            Self::List { items, .. } => items.iter_mut().map(|item| &mut item.blocks).collect(),
            Self::Quote(blocks) | Self::Callout { blocks, .. } => vec![blocks],
            Self::Steps(steps) => steps.iter_mut().collect(),
            Self::Tabs(panels) | Self::Accordions(panels) => panels.iter_mut().map(|(_, blocks)| blocks).collect(),
            _ => Vec::new(),
        }
    }

    /// The same lists, read only.
    pub fn children(&self) -> Vec<&Vec<Block>> {
        match self {
            Self::List { items, .. } => items.iter().map(|item| &item.blocks).collect(),
            Self::Quote(blocks) | Self::Callout { blocks, .. } => vec![blocks],
            Self::Steps(steps) => steps.iter().collect(),
            Self::Tabs(panels) | Self::Accordions(panels) => panels.iter().map(|(_, blocks)| blocks).collect(),
            _ => Vec::new(),
        }
    }
}
