//! What the "Agent from a description" sheet shows, and the events it sends to its host.

use crate::domain::PostId;
use crate::state::forge::conjure::{AgentSpec, ExampleChip, Gate, Tweak};

/// Default "how many" of a panel.
pub const DEFAULT_PANEL_SIZE: u8 = 3;
/// Starting position of both sliders.
pub const DEFAULT_KNOB: u8 = 50;

/// One agent, or a panel of complementary ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConjureMode {
    #[default]
    One,
    Panel,
}

impl ConjureMode {
    pub const ALL: [Self; 2] = [Self::One, Self::Panel];

    pub const fn key(self) -> &'static str {
        match self {
            Self::One => "one",
            Self::Panel => "panel",
        }
    }
}

/// Where a request stands.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum ConjureStatus {
    #[default]
    Idle,
    /// Waiting for the model (`Some(key)` while a tweak chip runs).
    Running(Option<&'static str>),
    /// The request did not go out: no key, or quiet hours.
    Gated(Gate),
    /// The request failed; the message is display-safe.
    Failed(String),
}

/// A post the agent reacts to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inspiration {
    pub id: PostId,
    pub text: String,
}

/// The open sheet.
#[derive(Debug, Clone, Default)]
pub struct ConjureSheet {
    pub mode: ConjureMode,
    pub example: Option<ExampleChip>,
    /// "How surprising" and "how detailed", `0..=100`.
    pub surprise: u8,
    pub detail: u8,
    pub panel_size: u8,
    pub inspiration: Vec<Inspiration>,
    pub status: ConjureStatus,
    /// The one-agent preview.
    pub spec: Option<AgentSpec>,
    /// The panel preview, and the card the tweak chips act on.
    pub panel: Vec<AgentSpec>,
    pub selected: usize,
    /// Keys the last tweak changed (highlighted in the preview).
    pub changed: Vec<String>,
    /// The preview came from the offline roll.
    pub offline: bool,
    /// Names of the agents just created ("new agent born").
    pub born: Vec<String>,
}

impl ConjureSheet {
    pub fn new(mode: ConjureMode, inspiration: Vec<Inspiration>) -> Self {
        Self { mode, surprise: DEFAULT_KNOB, detail: DEFAULT_KNOB, panel_size: DEFAULT_PANEL_SIZE, inspiration, ..Self::default() }
    }

    /// The preview the tweak chips act on (the single agent, or the selected panel card).
    pub fn current(&self) -> Option<&AgentSpec> {
        match self.mode {
            ConjureMode::One => self.spec.as_ref(),
            ConjureMode::Panel => self.panel.get(self.selected),
        }
    }

    /// Mutable [`Self::current`].
    pub fn current_mut(&mut self) -> Option<&mut AgentSpec> {
        match self.mode {
            ConjureMode::One => self.spec.as_mut(),
            ConjureMode::Panel => self.panel.get_mut(self.selected),
        }
    }

    /// Whether there is anything to create.
    pub fn has_preview(&self) -> bool {
        self.current().is_some()
    }

    pub fn is_running(&self) -> bool {
        matches!(self.status, ConjureStatus::Running(_))
    }

    /// Forgets the previews (a new prompt, or another mode).
    pub fn clear_preview(&mut self) {
        self.spec = None;
        self.panel.clear();
        self.selected = 0;
        self.changed.clear();
        self.offline = false;
        self.status = ConjureStatus::Idle;
    }
}

/// Everything the sheet asks its host to do.
#[derive(Debug, Clone, PartialEq)]
pub enum ConjureEvent {
    Close,
    SetMode(ConjureMode),
    PickExample(ExampleChip),
    SetSurprise(u8),
    SetDetail(u8),
    SetPanelSize(u8),
    RemoveInspiration(usize),
    /// Sends the prompt to the model (through the gates).
    Generate,
    /// Past the quiet-hours gate.
    GenerateAnyway,
    /// "Random but coherent", offline.
    RollOffline,
    Stop,
    Tweak(Tweak),
    /// The free-text tweak typed under the chips.
    TweakFree,
    SelectCard(usize),
    Create,
    OpenInForge,
    OpenAiSettings,
    /// After a celebration: a fresh prompt.
    Another,
}
