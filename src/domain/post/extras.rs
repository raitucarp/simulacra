//! Engine metadata of a generated post: its mood, image prompt, the tools the agent used and
//! the sources it drew on. Persisted as one JSON column; empty for typed human posts.
//! Imported and captured posts record their origin and the passage they cite.

mod lenient; // N16–N20
mod source;

pub use source::{SourceKind, SourceRef, ToolUse};

use super::provenance::PostOrigin;
use crate::domain::symbols::PostSymbols;
use serde::{Deserialize, Serialize};

/// Structured-output fields and tool provenance attached to an agent post.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct PostExtras {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mood: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_prompt: Option<String>,
    /// Tool calls made while composing, in order.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub tools: Vec<ToolUse>,
    /// Documents, posts, profiles and pages the tools returned.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<SourceRef>,
    /// Set on imported and captured posts (captures make up the Inbox).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<PostOrigin>,
    /// Images attached in the composer, with alt text (sb C3); `image_path` holds the first.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub images: Vec<crate::domain::media::ImageAttachment>,
    /// Local files attached in the composer (L2), linked where they are.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<crate::domain::media::FileRef>,
    /// Entry kind, state, signifiers and custom icons (shown in place of the avatar).
    #[serde(skip_serializing_if = "PostSymbols::is_empty")]
    pub symbols: PostSymbols,
    /// The colour the post's container is tinted with (sb C1); unknown keys read as none.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "super::tint::lenient")]
    pub tint: Option<super::tint::Tint>,
    /// The version the post shows (V3, V4); `None` until its first edit.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub head: Option<crate::domain::data::history::VersionHead>,
    /// The version of the post it replies to when it was written (V12).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replied_version: Option<crate::domain::data::history::SemVer>,
    /// The boxes the reader ticked (D6): kept out of the text, so ticking makes no version.
    #[serde(skip_serializing_if = "crate::domain::todo::state::TodoState::is_empty")]
    pub todo_state: crate::domain::todo::state::TodoState,
    /// The sealed text of a locked post (X2); `content` then holds only the placeholder.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lock: Option<super::lock::PostLock>,
    /// The latest run of each code block (P6); saving one never makes a new version.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub code_runs: Vec<crate::domain::code::CodeRun>,
    /// N2: the span of the parent a margin reply answers.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anchor: Option<super::anchor::SpanAnchor>,
    /// N3: the post is a garden note, out of the stream, at this stage.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub garden: Option<super::garden::GardenNote>,
    /// N6: the reply starts a what-if branch of the thread.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branch: Option<super::branch::BranchPoint>,
    /// N7: a vault passage the post quotes verbatim, pinned to its document (boxed: posts stay small).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pinned: Option<Box<super::pinned::PinnedQuote>>,
    /// N8: who besides the author may read it (`None`: everyone; boxed).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audience: Option<Box<super::audience::Audience>>,
    /// N9: the post was asked of the room: who was asked, and the accepted answer (boxed).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub question: Option<Box<super::question::Question>>,
    /// N10: its place in a series (boxed).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub series: Option<Box<super::series::SeriesEntry>>,
    /// N11: a voice note: its audio file, length and transcript (boxed).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub voice: Option<Box<super::voice::VoiceNote>>,
    /// N12: a hand drawing: its strokes and the SVG file saved from them (boxed).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ink: Option<Box<super::ink::InkDrawing>>,
    /// N14: the post was retracted or corrected, and why (boxed).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub correction: Option<Box<super::correction::Correction>>,
    /// N13: when the claim was last confirmed to still hold (boxed).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check: Option<Box<super::still_true::StillTrue>>,
    /// N15: on a thread's root, the vault document the thread was distilled into (boxed).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distilled: Option<Box<super::distill::Distilled>>,
    /// N16: the agents asked to reply through lenses, and the lens a reply was written through.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "lenient::lenient")]
    pub fan: Option<Box<super::lens::LensFan>>,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "lenient::lenient")]
    pub lens: Option<super::lens::Lens>,
    /// N17: the term the post defines, and what it means.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "lenient::lenient")]
    pub defines: Option<Box<super::glossary::Definition>>,
    /// N18: the question was marked answered (and by which post).
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "lenient::lenient")]
    pub answered: Option<Box<super::open_question::Answered>>,
    /// N19: the post changed the user's mind: the post it revises and what they used to think.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "lenient::lenient")]
    pub mind_change: Option<Box<super::mind::MindChange>>,
    /// N20: its text in the language the user is learning.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "lenient::lenient")]
    pub translation: Option<Box<super::translation::Translation>>,
    #[serde(default, skip_serializing_if = "Option::is_none")] pub by_rule: Option<crate::domain::PostId>, // the rule that wrote this post (if-then posts)
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "lenient::lenient")] pub made: Option<Box<super::made_with::MadeWithAi>>, // U-15, U-17: what AI had a hand in it (older posts: none)
    #[serde(default, skip_serializing_if = "std::ops::Not::not")] pub immutable: bool, // immutable posts: every change is a new version; retracted, never deleted
    /// Alchemy: the graph (and its output node) that wrote this post.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alchemy: Option<Box<crate::domain::alchemy::AlchemyMark>>,
    /// Post properties: `key → post` attributes (on the user's own posts, kept in its versions), and the user's properties on a post they cannot edit.
    #[serde(default, skip_serializing_if = "Vec::is_empty", deserialize_with = "super::properties::lenient_list")]
    pub properties: Vec<super::properties::PostProperty>,
    #[serde(default, skip_serializing_if = "Vec::is_empty", deserialize_with = "super::properties::lenient_list")]
    pub annotations: Vec<super::properties::PostProperty>,
    /// The Text studio: the live modifier stack, text-world edits and cached agent answers.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "lenient::lenient")]
    pub studio: Option<Box<crate::domain::text_ops::TextStudio>>,
    /// Frames: the place this piece holds on the frame it replies to.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "lenient::lenient")]
    pub slot: Option<crate::domain::frames::Slot>,
}

impl PostExtras {
    /// Whether nothing is recorded (the column then stores `{}`).
    pub fn is_empty(&self) -> bool {
        self == &Self::default()
    }

    /// Whether there is anything to show behind the post (the origin, images, files, symbols, tint,
    /// version, ticks, lock, code runs, margin anchor, garden note, branch pointer, pinned quote, audience, question, series, voice note, drawing, correction, check, distilled document, lens fan, definition, answer, change of mind, translation and frame slot alone are not).
    pub fn has_details(&self) -> bool {
        Self { origin: None, images: Vec::new(), files: Vec::new(), symbols: PostSymbols::default(), tint: None, head: None, replied_version: None, todo_state: Default::default(), lock: None, code_runs: Vec::new(), anchor: None, garden: None, branch: None, pinned: None, audience: None, question: None, series: None, voice: None, ink: None, correction: None, check: None, distilled: None, fan: None, lens: None, defines: None, answered: None, mind_change: None, translation: None, slot: None, studio: None, immutable: false, properties: Vec::new(), annotations: Vec::new(), ..self.clone() } != Self::default()
    }

    /// Adds `source` unless an identical reference is already listed.
    pub fn add_source(&mut self, source: SourceRef) {
        if !self.sources.contains(&source) {
            self.sources.push(source);
        }
    }
}

