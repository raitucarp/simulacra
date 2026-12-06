//! The pictures of research canvases: its starter boards and the small icons of its
//! connection types.

use super::keys::{IllustrationKind, ILLUSTRATION_EXT, ILLUSTRATION_ROOT};
use crate::domain::canvas::{LinkKind, Template};

art_keys! {
    /// The picture of a starter board, one per template.
    CanvasArt in "canvas" as TraitCard {
        ResearchBoard => "research_board", LiteratureMap => "literature_map",
        ArgumentWeb => "argument_web", CharacterWeb => "character_web",
    }
}

art_keys! {
    /// The small icon of a connection type, one per type.
    LinkArt in "canvas_links" as TraitCard {
        Supports => "supports", Contradicts => "contradicts", Causes => "causes", LeadsTo => "leads_to",
        ExampleOf => "example_of", PartOf => "part_of", QuestionFor => "question_for", Answers => "answers",
        Custom => "custom",
    }
}

impl CanvasArt {
    pub const fn of(template: Template) -> Self {
        match template {
            Template::ResearchBoard => Self::ResearchBoard,
            Template::LiteratureMap => Self::LiteratureMap,
            Template::ArgumentWeb => Self::ArgumentWeb,
            Template::CharacterWeb => Self::CharacterWeb,
        }
    }
}

impl LinkArt {
    pub const fn of(kind: LinkKind) -> Self {
        match kind {
            LinkKind::Supports => Self::Supports,
            LinkKind::Contradicts => Self::Contradicts,
            LinkKind::Causes => Self::Causes,
            LinkKind::LeadsTo => Self::LeadsTo,
            LinkKind::ExampleOf => Self::ExampleOf,
            LinkKind::PartOf => Self::PartOf,
            LinkKind::QuestionFor => Self::QuestionFor,
            LinkKind::Answers => Self::Answers,
            LinkKind::Custom => Self::Custom,
        }
    }
}
