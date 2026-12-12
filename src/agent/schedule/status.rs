//! Whether agents can speak right now, and if not, why (U-21): the one answer the title bar's
//! AI status chip and the tour's "Connect a model" step show.

/// What the status is read from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StatusInputs {
    /// A model key is set (Settings › AI & Models, or any stored credential).
    pub has_key: bool,
    /// The last model call failed and nothing has succeeded since.
    pub failing: bool,
    /// Settings › Agents › Autonomous posting.
    pub autonomy: bool,
    /// Inside the quiet hours.
    pub quiet: bool,
}

/// Where agents stand, the first reason that holds them back winning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentsStatus {
    /// No model is connected: agents cannot write at all.
    NoModel,
    /// The model is connected but its last call failed.
    Failing,
    /// Agents write only when asked (autonomous posting is off).
    AskOnly,
    /// Agents rest until the quiet hours end; what the user asks for still runs.
    Quiet,
    /// Agents write when asked and on their own.
    Live,
}

impl AgentsStatus {
    /// The status of `inputs`.
    pub fn of(inputs: StatusInputs) -> Self {
        match inputs {
            StatusInputs { has_key: false, .. } => Self::NoModel,
            StatusInputs { failing: true, .. } => Self::Failing,
            StatusInputs { autonomy: false, .. } => Self::AskOnly,
            StatusInputs { quiet: true, .. } => Self::Quiet,
            _ => Self::Live,
        }
    }

    /// Stable key (locale keys `agents_status.<key>.label` and `.reason`).
    pub const fn key(self) -> &'static str {
        match self {
            Self::NoModel => "no_model",
            Self::Failing => "failing",
            Self::AskOnly => "ask_only",
            Self::Quiet => "quiet",
            Self::Live => "live",
        }
    }

    /// Whether an agent asked to write now would reach a model.
    pub const fn can_answer(self) -> bool {
        !matches!(self, Self::NoModel)
    }

    /// Whether agents post on their own now.
    pub const fn posts_on_its_own(self) -> bool {
        matches!(self, Self::Live)
    }

    /// Whether the chip should catch the eye (something needs the user).
    pub const fn needs_attention(self) -> bool {
        matches!(self, Self::NoModel | Self::Failing)
    }
}
