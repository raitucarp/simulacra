//! Application shell: the root [`AppView`] window with its title bar, three resizable
//! columns (navigation, feed / agent workspace, intelligence panel) and overlays.
//!
//! - `view` / `*_state`: the view struct and its grouped state (incl. the scheduler).
//! - `construct`: window-level construction and input subscriptions.
//! - `lab_selection` / `forge_host`: the roster selection and the Agent Forge it opens.
//! - `handlers`: event handlers by responsibility; `binder` wires them to callbacks.
//! - `render`: section builders composed by `impl Render`.

mod arena_host;
mod binder;
mod cadence_host; // WS4
mod consts;
mod construct;
mod compose_sources; // the composer suggestion popover
mod credential_state;
mod data_host; mod networks_host; // sb F2; U-59: Manage networks
mod docs_host; // WS6
mod idea_host; mod thought_host; mod property_host; // N6–N10, N16–N20, post properties
mod lock_host; // X4
mod forge_host;
mod forge_suggest;
mod lab_selection;
mod feed_budget; // N4
mod feed_state;
mod graph_state;
mod guides_host; // visual guides
mod history_host; // P17
mod handlers;
mod image_ideas_state;
mod conjure_state; // agent from a description
mod import_state;
mod insights_host;
mod journal_host;
mod journey_host; // WS4
mod inspector_state;
mod jobs; // U-12, U-10: background work with a pill
mod lab_state;
mod failed_runs; // U-13: runs whose model call failed
mod lens_host; // sb F3
mod learning_host;
mod media_state;
mod panels;
mod post_actions_state;
mod review_host;
mod render;
mod scheduler_state;
mod reactions_host; // epic R
mod symbols_host; // epic S
mod packs_host; // WS5
mod tasks_host; // D9
mod rules_host; mod rules_rows; mod rules_draft; mod rules_editing; mod rules_actions; // if-then posts
mod frames_host; mod frames_map_host; mod frames_screen_host; mod versions_host; // frames (their map-shaped boards and the Frames screen); immutable posts
mod canvas_host; mod canvas_props; // research canvases (and the post properties they draw)
mod alchemy_host; // alchemy
mod studio_host; // the Text studio
mod publish_host; mod publish_rows; mod publish_events; mod publish_run; mod publish_entry; // publications
mod search_host; // Q4
mod workspaces_host; // the title bar's workspaces
mod code_host; // P1
mod recommend_host;
mod semantic_state;
mod spend_host; // sb P16
mod stream_list;
mod stream_splice;
mod thinking_host;
mod settings_draft;
mod settings_ui;
mod vault_host;
mod view;

#[cfg(test)]
mod tests;

pub use feed_state::FeedState;
pub use graph_state::GraphState;
pub use import_state::ImportUi;
pub use lab_state::{LabState, LlmInputs};
pub use media_state::MediaHost;
pub use scheduler_state::SchedulerState;
pub use semantic_state::SemanticState;
pub use settings_draft::SettingsDraft;
pub use settings_ui::SettingsUi;
pub use view::{AppView, ChromeState};
