//! Panes hosted by the settings rows: the AI provider pane, the scheduler status and the
//! Appearance pane (theme gallery and editor).

mod about;
mod ai;
mod ai_fields;
mod appearance;
pub(super) mod common;
mod dev_api; // WS1
mod engine;
mod illustration_packs; // WS5
mod last_error; // U-13: the Last AI error row
mod licences; // S13
mod runtimes; // P1
mod symbol_sets; // S13
mod usage; // P12: the usage meter

pub(super) use about::render_about;
pub(super) use ai::render_ai_pane;
pub use appearance::{AppearanceEvent, AppearancePanel};
pub(super) use dev_api::render_dev_api_status;
pub(super) use engine::render_scheduler_status;
pub(super) use illustration_packs::render_illustration_packs;
pub use illustration_packs::{pack_error_text, DownloadableView, IllustrationPacksProps, PackAction, PackCallback, PackCardView};
pub(super) use licences::render_licences;
pub(super) use last_error::render_last_error;
pub(super) use runtimes::render_runtimes;
pub use runtimes::{checked_label, RuntimeAction, RuntimeCallback, RuntimesProps};
pub use licences::LicenceView;
pub(super) use symbol_sets::render_symbol_sets;
pub(super) use usage::render_usage;
pub use symbol_sets::{action_set, set_label, SetDownload, SymbolSetAction, SymbolSetCallback, SymbolSetsProps};
