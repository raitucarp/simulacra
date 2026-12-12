//! Everything the data views ask the shell to do.

use crate::domain::data::saved::ItemRef;
use crate::domain::document::CollectionId;
use crate::domain::post::auto_delete::DeleteAfter;
use crate::domain::preferences::ArchiveAfter;
use crate::domain::{PostId, ProfileId};
use gpui_kit::{App, Window};
use std::rc::Rc;

/// Which shelf the Saved view shows.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum SavedTarget {
    #[default]
    Bookmarks,
    Collection(CollectionId),
}

/// The export dialog's scope choice (the details come with their own events).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScopeKind {
    Everything,
    Collection,
    DateRange,
    Persona,
}

impl ScopeKind {
    pub const ALL: [Self; 4] = [Self::Everything, Self::Collection, Self::DateRange, Self::Persona];

    /// Stable key (locale keys `data.export.scope.<key>`, element ids).
    pub const fn key(self) -> &'static str {
        match self {
            Self::Everything => "everything",
            Self::Collection => "collection",
            Self::DateRange => "date_range",
            Self::Persona => "persona",
        }
    }
}

/// One interaction with a data view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DataEvent {
    /// Post "…" menu.
    EditPost(PostId),
    /// Archives the post (`true`) or brings it back to the feed (Y5).
    SetArchived(PostId, bool),
    /// Archives the post this long after it went out (Y6).
    SetAutoArchive(PostId, ArchiveAfter),
    /// Deletes the post this long from now (`None` keeps it, Y7).
    SetAutoDelete(PostId, Option<DeleteAfter>),
    /// Moves the post's entry to this state (S7).
    SetEntryState(PostId, crate::domain::symbols::EntryState),
    /// Clicks the box of the to-do at this index of the post (D6).
    ToggleTodo(PostId, usize),
    OpenPostHistory(PostId),
    ToggleBookmark(PostId),
    AddToCollection(PostId, CollectionId),
    RemoveFromCollection(PostId, CollectionId),
    /// "New collection…": the Saved view, ready to name it, with this post to add.
    NewCollectionFor(PostId),
    /// History sheet.
    OpenDocumentHistory(String),
    /// Picks version A of the comparison (and the version Restore acts on).
    SelectVersion(usize),
    /// Picks version B of the comparison (V6).
    CompareWith(usize),
    RestoreVersion(usize),
    /// Opens the composer on this older version of a post: saving starts a branch (V4).
    EditFromVersion(usize),
    /// Makes this version of a post the one it shows, keeping every other (V9).
    SwitchToVersion(usize),
    CloseHistory,
    /// Export dialog.
    OpenExport,
    SetScope(ScopeKind),
    PickCollection(CollectionId),
    PickPersona(ProfileId),
    /// Fills the date range with the last this many days.
    LastDays(i64),
    ToggleOriginals,
    ToggleJournal,
    RunExport,
    CloseExport,
    /// Snapshot and restore sheets.
    OpenSnapshot,
    CreateSnapshot,
    CloseSnapshot,
    OpenRestore,
    PickSnapshotFile,
    VerifySnapshot,
    ConfirmRestore,
    CloseRestore,
    /// Knowledge page: the Library / Saved switch and the Saved view.
    ShowLibrary,
    ShowSaved,
    SelectShelf(SavedTarget),
    CreateCollection,
    MoveItem { from: usize, to: usize },
    RemoveItem(ItemRef),
    EditNote(ItemRef),
    SaveNote,
    CancelNote,
    OpenItem(ItemRef),
    LearnShelf,
    /// Scheduled queue sheet (Y4).
    OpenScheduled,
    EditScheduled(PostId),
    PublishScheduledNow(PostId),
    CancelScheduled(PostId),
    CloseScheduled,
    /// The legend page (S9).
    OpenLegend,
    EditMeaning(crate::domain::symbols::SymbolRef),
    SaveMeaning,
    CancelMeaning,
    CloseLegend,
    /// N2: the margin sheet: replies to one passage of this post.
    ReplyInMargin(PostId),
    PickPassage(usize),
    SubmitMargin,
    CloseMargin,
    /// N3: plants the post in the garden at this stage, or returns it to the stream (`None`).
    SetGarden(PostId, Option<crate::domain::post::garden::Maturity>),
    /// N5: reads the post at this depth (`None`: as written), or asks an agent for that rendering.
    ShowDepth(PostId, Option<crate::domain::post::depth::Depth>),
    RenderDepth(PostId, crate::domain::post::depth::Depth),
    /// N6: the what-if branch sheet.
    Branch(super::branch_sheet::BranchEvent), DesignAgent(PostId), // and "Design an agent who would answer this…"
    /// N7: the quote sheet, and re-pinning a quote.
    Quote(super::quote_sheet::QuoteEvent),
    /// N8: who may read the post (`None`: everyone).
    SetAudience(PostId, Option<crate::domain::post::audience::Audience>),
    /// N9: asking the room, and accepting an answer.
    Question(super::question::QuestionEvent),
    /// N10: series.
    Series(super::series_sheet::SeriesEvent), Rule(PostId, Option<PostId>), RulesOn(PostId, bool), PlaceOnCanvas(PostId, Option<PostId>), // if-then posts: a new rule on this post, or editing one that watches it; pausing (false) or resuming every rule on it; research canvases: place it on this canvas, or on a new one
    Frame(crate::ui::features::frames::FrameEvent), TextStudio(crate::ui::features::text_studio::StudioEvent), Property(crate::ui::features::properties::PropertyEvent), Versions(super::versions_menu::VersionsMenuEvent), OpenInAlchemy(PostId), AskAgain(PostId), // frames; the Text studio; post properties; immutable posts; alchemy: a new graph reading the post: the picker, the sheet of every property, the inspector's backlinks; U-17: ask an agent's post again
    /// N11, N12: the voice note and drawing sheets; N13: "Still true?"; N14: retracting and correcting; N15: distilling a thread; N16–N20 (one event).
    Voice(super::voice_sheet::VoiceEvent), Ink(super::ink_sheet::InkEvent), Correction(super::correction_sheet::CorrectionEvent), Check(super::check::CheckEvent), Distill(super::distill::DistillEvent), Thought(super::thought_events::ThoughtEvent),
    /// The monthly migration review (S16).
    OpenReview,
    ReviewDecide(crate::domain::symbols::ReviewChoice),
    ReviewSummary,
    CloseReview, Publication(crate::ui::features::publish::PostPublishEvent), Trash(super::trash::TrashEvent), Networks(crate::ui::features::networks::NetworksEvent), // publications: a post or collection into one, or a new one; U-09: the Trash sheet; U-59: Manage networks
}

/// Sends a data event to the shell.
pub type DataAction = Rc<dyn Fn(DataEvent, &mut Window, &mut App) + 'static>;
