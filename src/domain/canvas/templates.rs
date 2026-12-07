//! Starter boards: a few labelled groups, a sticky note or two to fill in, and the
//! connections between those notes. Group names and note texts are locale keys
//! (`canvas.template.<template>.<part>`), translated when the board is made.

use super::geometry::BoardRect;
use super::link::LinkKind;
use crate::domain::document::keyed::keyed_enum;
use crate::domain::post::Tint;

keyed_enum! {
    /// A starter board. Keys are persisted.
    Template {
        ResearchBoard => "research_board",
        LiteratureMap => "literature_map",
        ArgumentWeb => "argument_web",
        CharacterWeb => "character_web",
    }
}

/// A group of a starter board: its name's key, place, colour and the group it sits in (an
/// index into the same list).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GroupSeed {
    pub part: &'static str,
    pub rect: BoardRect,
    pub tint: Option<Tint>,
    pub parent: Option<usize>,
}

/// A sticky note of a starter board: its text's key and top-left corner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoteSeed {
    pub part: &'static str,
    pub at: (i32, i32),
}

/// A connection between two notes (indices into the notes).
pub type LinkSeed = (usize, usize, LinkKind);

const fn group(part: &'static str, rect: BoardRect, tint: Option<Tint>, parent: Option<usize>) -> GroupSeed {
    GroupSeed { part, rect, tint, parent }
}

const fn note(part: &'static str, x: i32, y: i32) -> NoteSeed {
    NoteSeed { part, at: (x, y) }
}

const R: fn(i32, i32, i32, i32) -> BoardRect = BoardRect::new;

impl Template {
    /// The groups of the board.
    pub fn groups(self) -> Vec<GroupSeed> {
        match self {
            Self::ResearchBoard => vec![group("question", R(0, 0, 900, 240), Some(Tint::Sky), None), group("sources", R(0, 300, 420, 480), Some(Tint::Slate), None), group("findings", R(480, 300, 420, 480), Some(Tint::Mint), None), group("open", R(0, 840, 900, 240), Some(Tint::Amber), None)],
            Self::LiteratureMap => vec![group("themes", R(0, 0, 560, 400), Some(Tint::Violet), None), group("works", R(620, 0, 560, 820), Some(Tint::Slate), None), group("key_works", R(660, 80, 480, 320), Some(Tint::Amber), Some(1)), group("gaps", R(0, 460, 560, 360), Some(Tint::Rose), None)],
            Self::ArgumentWeb => vec![group("claim", R(320, 0, 400, 260), Some(Tint::Sky), None), group("for", R(0, 320, 500, 520), Some(Tint::Mint), None), group("evidence", R(40, 560, 420, 240), Some(Tint::Slate), Some(1)), group("against", R(560, 320, 500, 520), Some(Tint::Rose), None)],
            Self::CharacterWeb => vec![group("main", R(300, 0, 520, 280), Some(Tint::Violet), None), group("allies", R(0, 340, 520, 360), Some(Tint::Mint), None), group("rivals", R(600, 340, 520, 360), Some(Tint::Rose), None), group("places", R(0, 760, 1120, 260), Some(Tint::Amber), None)],
        }
    }

    /// The sticky notes to fill in.
    pub fn notes(self) -> Vec<NoteSeed> {
        match self {
            Self::ResearchBoard => vec![note("note_question", 40, 60)],
            Self::LiteratureMap => vec![note("note_theme", 40, 60)],
            Self::ArgumentWeb => vec![note("note_claim", 360, 60), note("note_reason", 40, 360), note("note_objection", 600, 360)],
            Self::CharacterWeb => vec![note("note_hero", 340, 60), note("note_rival", 640, 380)],
        }
    }

    /// The connections between the notes.
    pub fn links(self) -> Vec<LinkSeed> {
        match self {
            Self::ArgumentWeb => vec![(1, 0, LinkKind::Supports), (2, 0, LinkKind::Contradicts)],
            Self::CharacterWeb => vec![(1, 0, LinkKind::Contradicts)],
            Self::ResearchBoard | Self::LiteratureMap => Vec::new(),
        }
    }

    /// Locale key of one part of the board.
    pub fn text_key(self, part: &str) -> String {
        format!("canvas.template.{}.{part}", self.key())
    }
}
