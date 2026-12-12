//! Data ownership views (sb F2): the post menu's Edit, History, Bookmark and collection
//! items with the card's "edited" mark; the history sheet with its word diff; the export
//! dialog; the encrypted snapshot and restore sheets; and the Knowledge page's Saved view.
//!
//! Every view here is stateless: the shell keeps the state (`shell::data_host`) and receives
//! one [`DataEvent`] per interaction.

mod diff_view;
mod events;
mod export;
mod history;
mod history_compare; mod history_log; mod history_rows; mod version_tree; // V5: the version tree
mod legend; // S9
mod lifecycle_menu; // Y5, Y6
mod garden_menu; // N3
mod depth_dial; // N5
mod margin; // N2
mod branch_sheet; // N6
mod quote_sheet; // N7
mod question; // N9
mod series_sheet; // N10
mod voice_sheet; // N11
mod ink_pad; mod ink_sheet; // N12
mod correction_sheet; // N14
mod check; // N13
mod distill; // N15
mod post_facts; mod idea_menu; // N3, N6–N10
mod care_menu; // N11–N15
mod thought_events; mod thought_menu; mod lens_sheet; mod glossary_sheet; mod questions_sheet; mod mind_sheet; mod translation_sheet; // N16–N20
mod post_menu;
mod menu_groups;
mod edited_mark; // V8
mod replied; // V12
mod review; // S16
mod saved;
mod scheduled; mod trash; // Y4; U-09: the Trash
pub(crate) mod sheet;
mod state_menu; // S7
mod rules_menu; mod rule_marks; mod publish_menu; mod canvas_menu; // if-then posts; publications; research canvases
mod versions_menu; mod version_badge; // immutable posts
pub use versions_menu::{PostVersions, ReviseFocus, VersionFacts, VersionsMenuEvent}; pub use version_badge::render_version_badge;
pub use canvas_menu::RECENT_CANVASES;
pub use rule_marks::render_rule_marks;
mod snapshot;
mod text;
mod unlock; // X4

pub use events::{DataAction, DataEvent, SavedTarget, ScopeKind};
pub use export::{render_export_sheet, ExportDialog};
pub use legend::{render_legend_sheet, LegendView};
pub use margin::{render_margin_sheet, MarginDialog};
pub use branch_sheet::{render_branch_sheet, BranchDialog, BranchEvent};
pub use quote_sheet::{listed_passages, render_quote_sheet, QuoteDialog, QuoteEvent};
pub use post_facts::{IdeaSource, PostFacts, WatchingRule};
pub use question::{render_answers, AnswerRow, OpenAnswer, QuestionEvent};
pub use series_sheet::{render_series_sheet, SeriesDialog, SeriesEvent};
pub use voice_sheet::{render_voice_sheet, VoiceDialog, VoiceEvent};
pub use ink_pad::InkPad;
pub use ink_sheet::{render_ink_sheet, InkDialog, InkEvent};
pub use correction_sheet::{render_correction_sheet, CorrectionDialog, CorrectionEvent};
pub use check::CheckEvent;
pub use distill::DistillEvent;
pub use thought_events::ThoughtEvent; pub use lens_sheet::{lens_name, render_lens_sheet, LensDialog, LensEvent}; // N16–N20
pub use glossary_sheet::{render_glossary_sheet, GlossaryDialog, GlossaryEvent}; // N17
pub use questions_sheet::{render_questions_sheet, QuestionsEvent}; // N18
pub use mind_sheet::{render_mind_sheet, MindDialog, MindEvent}; // N19
pub use translation_sheet::{render_words_sheet, TranslateEvent, WordsDialog}; // N20
pub use depth_dial::{depth_label, render_depth_dial, DepthView};
pub use history::{render_history_sheet, HistorySheet}; pub use diff_view::{render_diff, render_stats}; pub use history_rows::version_list_column; pub use history_compare::comparison; pub use history_log::render_edit_log; // the Versions place
pub use edited_mark::render_edited_mark;
pub use menu_groups::{data_menu, DataMenu};
pub use post_menu::{DataControls, DataSource};
pub use replied::{render_replied_hint, replied_text};
pub use review::{render_review_sheet, tally_text, ReviewView};
pub use saved::{render_knowledge_switch, render_saved_page, SavedItemView, SavedView, ShelfChip};
pub use scheduled::{render_scheduled_sheet, ScheduledRow}; pub use trash::{render_trash_sheet, TrashEvent, TrashRow};
pub use sheet::closes_on_escape; pub(crate) use sheet::{footer as sheet_footer, heading as sheet_heading, hint as sheet_hint, notice as sheet_notice, sheet_frame, SheetParts}; // frames: the gallery
pub use snapshot::{render_restore_sheet, render_snapshot_sheet, RestoreDialog, RestoreStep, SnapshotDialog};
pub(crate) use snapshot::strength_meter;
pub use text::{format_date, format_time, tr};
pub use unlock::{render_unlock_sheet, UnlockAction, UnlockDialog, UnlockEvent};

#[cfg(test)]
mod tests;
