//! [`CommandCategory`] (M1): what a command is about, so the palette can list its commands
//! under headings. Seeded from the shortcut sheet's groups (Navigation, Writing); categories
//! without a command yet (Developer) are added with their first command.

use super::ids::CommandId;

/// A heading of the palette's commands, in display order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CommandCategory {
    /// Going somewhere: screens, panels, the palette itself, switching network or persona.
    Navigate,
    /// Making something new: threads, notes, agents, entries, debates, imports.
    Create,
    /// Acting on the thought open in the inspector.
    Post,
    /// Beliefs, predictions, questions and symbols.
    Thinking,
    /// Habits: mood, focus, the monthly review.
    Practice,
    /// Quests, badges, the forest and the Pomodoro (WS4).
    Journey,
    Insights,
    /// The in-app documentation (WS6).
    Docs,
    /// Preferences, backups and help with the app.
    Settings,
}

impl CommandCategory {
    pub const ALL: [Self; 9] = [Self::Navigate, Self::Create, Self::Post, Self::Thinking, Self::Practice, Self::Journey, Self::Insights, Self::Docs, Self::Settings];

    /// Locale key of the heading.
    pub const fn title_key(self) -> &'static str {
        match self {
            Self::Navigate => "palette.category.navigate",
            Self::Create => "palette.category.create",
            Self::Post => "palette.category.post",
            Self::Thinking => "palette.category.thinking",
            Self::Practice => "palette.category.practice",
            Self::Journey => "palette.category.journey",
            Self::Insights => "palette.category.insights",
            Self::Docs => "palette.category.docs",
            Self::Settings => "palette.category.settings",
        }
    }
}

use CommandCategory as K;
use CommandId as C;

impl CommandId {
    /// Whether it belongs to the Journey, hidden while that is off (WS4).
    pub const fn is_journey(self) -> bool {
        matches!(self, C::GoJourney | C::JourneyQuests | C::JourneyCabinet | C::JourneyForest | C::PomodoroToggle | C::PomodoroSkip | C::PomodoroVoid)
    }

    /// The heading this command is listed under.
    pub const fn category(self) -> CommandCategory {
        match self {
            C::GoTimeline | C::GoKnowledge | C::GoAgents | C::GoPersonas | C::GoMindGraph | C::GoReview | C::GoInsights | C::GoJournal | C::GoArena | C::GoTasks | C::GoRules | C::GoPublications | C::GoAlchemy | C::GoTextStudio | C::GoCanvas | C::GoVersions | C::GoFrames | C::GoSearch | C::GoJourney => K::Navigate,
            C::OpenInbox | C::OpenCollection | C::ScheduledPosts | C::OpenTrash | C::SwitchNetwork | C::ManageNetworks | C::SwitchPersona | C::ToggleSidebar | C::ToggleRightSidebar | C::OpenPalette | C::OpenCommands | C::SemanticSearch | C::FocusPosts | C::GoBack | C::GoForward => K::Navigate,
            C::NewThread | C::NewNote | C::NewVoiceNote | C::NewDrawing | C::ImportFile | C::NewAgent | C::NewAgentFromDescription | C::CreateNetwork | C::NewJournalEntry | C::NewTimeCapsule | C::NewRule | C::NewPublication | C::NewAlchemy => K::Create,
            C::NewDebate | C::NewThoughtExperiment | C::NewConnectionMap | C::ImageIdeas | C::ThinkItThrough | C::FrameEisenhower | C::FrameSixHats | C::FrameDecisionMatrix | C::FrameZwickyBox | C::FrameProductiveThinking | C::FrameInversion | C::FrameSbi | C::FrameOodaLoop | C::FrameConflictResolution | C::FrameLadderOfInference | C::FrameAbstractionLadder | C::FrameIceberg | C::FrameMintoPyramid | C::FrameSecondOrder | C::FrameImpactEffort | C::FrameHardChoice | C::FrameSpeedOrQuality | C::FrameCynefin | C::FrameIssueTree | C::FrameFirstPrinciples | C::FrameIshikawa | C::FrameConnectionCircles | C::FrameBalancingLoop | C::FrameReinforcingLoop | C::FrameConceptMap => K::Create,
            C::PinThread | C::BookmarkPost | C::FindSimilar | C::LearnPost | C::PostActions | C::ToggleOutline | C::ShowArgumentMap | C::DebateOpenThought | C::ExperimentOpenThought => K::Post,
            C::ResolveDuePredictions | C::OpenQuestions | C::SymbolKey => K::Thinking,
            C::LogMood | C::StartFocus | C::MigrationReview => K::Practice,
            C::JourneyQuests | C::JourneyCabinet | C::JourneyForest | C::PomodoroToggle | C::PomodoroSkip | C::PomodoroVoid => K::Journey,
            C::InsightsOverview | C::InsightsNetwork | C::InsightsSets | C::InsightsSymmetry | C::InsightsCategories | C::InsightsEmbedding | C::InsightsActivity => K::Insights,
            C::InsightsCalibration | C::InsightsTensions | C::InsightsTimeline | C::InsightsDiversity | C::InsightsReadability => K::Insights,
            C::OpenDocs | C::SearchDocs => K::Docs, // WS6
            C::WorkspaceWrite | C::WorkspaceThink | C::WorkspaceShape | C::WorkspaceMap | C::WorkspaceKnow | C::WorkspaceAgents | C::WorkspacePublish | C::WorkspaceAutomate => K::Navigate,
            C::NewWorkspace => K::Create,
            C::OpenSettings | C::OpenAppearance | C::SupportSimulacra | C::ShowShortcuts | C::ReplayWelcome | C::ScreenGuide | C::ShowGuides | C::ExportBundle | C::EncryptedSnapshot | C::RestoreSnapshot | C::PauseRules => K::Settings,
        }
    }
}
