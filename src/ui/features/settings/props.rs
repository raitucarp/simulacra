//! The data the settings window shows, built by the shell on every render.

use super::callbacks::{SelectPresetModelCallback, SelectProviderCallback};
use crate::agent::LlmSettings;
use crate::domain::preferences::Preferences;
use crate::theme::{Density, TypeScale};
use gpui_kit::component::input::InputState;
use gpui_kit::{Entity, FocusHandle};

/// A human persona the user can author as.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersonaOption {
    pub id: String,
    pub name: String,
}

/// Live status of the autonomous scheduler.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SchedulerStatus {
    /// The scheduler switch.
    pub enabled: bool,
    pub heartbeat_seconds: u64,
    pub running: usize,
    pub queued: usize,
    /// The most recent model failure, already redacted.
    pub last_error: Option<LastAiErrorView>,
}

/// What was spent on AI, for the usage meter (P12), already written out.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UsageView {
    /// "12 requests · about 14,016 tokens".
    pub today: String,
    pub month: String,
    /// Today's share of the tighter daily cap, 0–1 (`None` without a cap).
    pub today_share: Option<f32>,
    /// Each agent (or the tools, the search index) this month: its name and its spend.
    pub sources: Vec<(String, String)>,
}

/// The latest failed model call, for the Last AI error row (U-13).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LastAiErrorView {
    /// When it failed, in local time.
    pub at: String,
    /// The provider, and the model when known ("OpenAI · gpt-4o").
    pub source: String,
    /// The plain reason.
    pub reason: String,
    /// The provider's own message, with every key redacted.
    pub detail: String,
}

impl LastAiErrorView {
    /// The text Copy puts on the clipboard.
    pub fn report(&self) -> String {
        [self.at.as_str(), self.source.as_str(), self.reason.as_str(), self.detail.as_str()].join("\n")
    }
}

/// The developer API's state for its Settings row (WS1).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DevApiView {
    pub running: bool,
    /// Its addresses, why it did not start, or that this build has none.
    pub line: String,
}

/// Read-only data of the window.
#[derive(Debug, Clone, PartialEq)]
pub struct SettingsData {
    pub prefs: Preferences,
    /// The theme scales owned by the Appearance pane.
    pub density: Density,
    pub type_scale: TypeScale,
    pub personas: Vec<PersonaOption>,
    pub database_path: String,
    pub media_path: String,
    pub scheduler: SchedulerStatus,
    pub dev_api: DevApiView,
    /// The usage meter (P12).
    pub usage: UsageView,
    /// The search box text.
    pub query: String,
    /// The AI provider draft differs from the saved settings.
    pub ai_dirty: bool,
    /// The destructive command clicked once, waiting for the confirming click.
    pub confirming: Option<crate::ui::features::settings::SettingsCommand>,
    /// An embedding run is going: only then can Stop indexing stop something.
    pub indexing: bool,
    /// A backup is being written (U-12): Back up now waits for it.
    pub backing_up: bool,
}

/// Text inputs owned by the shell.
#[derive(Clone)]
pub struct SettingsInputs {
    pub search: Entity<InputState>,
    pub embedding_model: Entity<InputState>,
    /// The local server (or custom service) URL of the Embeddings category.
    pub embedding_endpoint: Entity<InputState>,
    pub style_prefix: Entity<InputState>,
    /// Focus of the category rail (arrow keys move between categories).
    pub rail_focus: FocusHandle,
}

/// The AI provider pane: the settings it shows, its inputs and its callbacks.
pub struct AiPaneProps {
    pub settings: LlmSettings,
    pub api_key: Entity<InputState>,
    pub model: Entity<InputState>,
    pub endpoint: Entity<InputState>,
    pub on_select_provider: SelectProviderCallback,
    pub on_select_preset: SelectPresetModelCallback,
    /// The Last AI error row (U-13).
    pub last_error: Option<LastAiErrorView>,
}
