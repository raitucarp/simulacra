//! What sort of thought a post is. The kind's key is persisted in the `posts.kind` column and
//! a feeling's emojis, intensity and note in `posts.kind_json` (M1); posts stored before
//! kinds existed read back as [`PostKind::Standard`].

mod feeling;
mod wire;

#[cfg(test)]
mod tests;

pub use feeling::{FeelingProblem, Intensity, MAX_FEELING_EMOJIS, MAX_FEELING_NOTE_CHARS};

use crate::domain::document::keyed::keyed_enum;

keyed_enum! {
    /// The key of each kind. Stored in `posts.kind`; never rename one.
    KindKey {
        /// An ordinary thought.
        Standard => "standard",
        /// A note on how the author feels.
        Feeling => "feeling",
        /// A question put to the network.
        Question => "question",
        /// An if-then rule (kept off the timeline).
        Rule => "rule",
        /// A research canvas (its board in `kind_json`).
        Canvas => "canvas",
        /// A graph on the alchemist's bench (a node editor for text).
        Alchemy => "alchemy",
        /// A chain of posts published as one text (kept off the timeline).
        Publication => "publication",
        /// A frame: a question worked through with a thinking tool.
        Frame => "frame",
    }
}

/// The form a post takes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum PostKind {
    /// An ordinary thought.
    #[default]
    Standard,
    /// How the author feels (M1): one to [`MAX_FEELING_EMOJIS`] emojis, how strongly, and a short optional note.
    Feeling { emojis: Vec<String>, intensity: Intensity, note: String },
    /// A question put to the network.
    Question,
    /// An if-then rule: when something happens to posts, do something with posts.
    Rule(Box<crate::domain::rules::RuleSpec>),
    /// A research canvas: posts placed on a board, grouped and connected.
    Canvas(Box<crate::domain::canvas::CanvasSpec>),
    /// A graph of the node editor for text: its text is the title, its spec the nodes and links.
    Alchemy(Box<crate::domain::alchemy::AlchemySpec>),
    /// A publication: a chain of posts with its metadata, template and releases.
    Publication(Box<crate::domain::publish::PublicationSpec>),
    /// A frame: its text is the question; its pieces are replies holding a slot.
    Frame(Box<crate::domain::frames::FrameSpec>),
}

impl PostKind {
    /// The kind's key.
    pub fn kind_key(&self) -> KindKey {
        match self {
            Self::Standard => KindKey::Standard,
            Self::Feeling { .. } => KindKey::Feeling,
            Self::Question => KindKey::Question,
            Self::Rule(_) => KindKey::Rule,
            Self::Canvas(_) => KindKey::Canvas,
            Self::Alchemy(_) => KindKey::Alchemy,
            Self::Publication(_) => KindKey::Publication,
            Self::Frame(_) => KindKey::Frame,
        }
    }

    /// Stable key (the `posts.kind` column, locale keys).
    pub fn key(&self) -> &'static str {
        self.kind_key().key()
    }

    /// Whether this is an ordinary thought (serde skips the field then).
    pub fn is_standard(&self) -> bool {
        *self == Self::Standard
    }

    /// Whether this is a feeling.
    pub fn is_feeling(&self) -> bool {
        matches!(self, Self::Feeling { .. })
    }

    /// A validated feeling: emojis trimmed (blanks and repeats dropped), the note trimmed.
    pub fn feeling(emojis: &[String], intensity: Intensity, note: &str) -> Result<Self, FeelingProblem> {
        let (emojis, note) = feeling::checked(emojis, note)?;
        Ok(Self::Feeling { emojis, intensity, note })
    }

    /// A feeling's emojis and note as one line of text (`None` for other kinds, or a feeling without emojis).
    pub fn feeling_text(&self) -> Option<String> {
        let Self::Feeling { emojis, note, .. } = self else { return None };
        (!emojis.is_empty()).then(|| format!("{} {note}", emojis.concat()).trim().to_string())
    }

    /// The kind stored under `key` with the `payload` of `posts.kind_json` (`Standard` for
    /// an unknown key; a feeling whose payload cannot be read keeps no emojis).
    pub fn from_stored(key: &str, payload: &str) -> Self {
        match KindKey::from_key(key).unwrap_or(KindKey::Standard) {
            KindKey::Standard => Self::Standard,
            KindKey::Question => Self::Question,
            KindKey::Feeling => wire::feeling_from_json(payload),
            KindKey::Rule => wire::rule_from_json(payload),
            KindKey::Canvas => wire::canvas_from_json(payload),
            KindKey::Alchemy => Self::Alchemy(Box::new(crate::domain::alchemy::spec_from_json(payload))),
            KindKey::Publication => wire::publication_from_json(payload),
            KindKey::Frame => Self::Frame(Box::new(crate::domain::frames::spec_from_json(payload))),
        }
    }

    /// The frame a frame post holds.
    pub fn frame(&self) -> Option<&crate::domain::frames::FrameSpec> {
        let Self::Frame(spec) = self else { return None };
        Some(spec)
    }

    /// The rule a rule post says.
    pub fn rule(&self) -> Option<&crate::domain::rules::RuleSpec> {
        let Self::Rule(spec) = self else { return None };
        Some(spec)
    }

    /// The board a canvas post holds.
    pub fn canvas(&self) -> Option<&crate::domain::canvas::CanvasSpec> {
        let Self::Canvas(spec) = self else { return None };
        Some(spec)
    }

    /// The graph an alchemy post holds.
    pub fn alchemy(&self) -> Option<&crate::domain::alchemy::AlchemySpec> {
        let Self::Alchemy(spec) = self else { return None };
        Some(spec)
    }

    /// The publication a publication post holds.
    pub fn publication(&self) -> Option<&crate::domain::publish::PublicationSpec> {
        let Self::Publication(spec) = self else { return None };
        Some(spec)
    }

    /// What `posts.kind_json` stores: a feeling's emojis, intensity and note, or a rule; empty otherwise.
    pub fn payload_json(&self) -> String {
        wire::payload_json(self)
    }
}
