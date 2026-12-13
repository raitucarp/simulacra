//! The command registry: pure data describing each [`CommandId`] (icon, kind, availability)
//! plus its localized title and search keywords. Shortcuts come from the central keymap.
//!
//! To add a command: add a variant to `ids.rs`, a row to [`COMMANDS`], the locale keys
//! `palette.cmd.<wire_key>` and `palette.cmd.<wire_key>_keywords`, and an arm in the shell's
//! command dispatcher.

use super::ids::CommandId;
use crate::ui::icons::LucideIcon;
use rust_i18n::t;

/// Locale key prefix of command titles (`palette.cmd.<wire_key>`).
const TITLE_KEY_PREFIX: &str = "palette.cmd.";
/// Locale key suffix of the comma-separated search keywords.
const KEYWORDS_KEY_SUFFIX: &str = "_keywords";

/// Where a command is listed in the palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandKind {
    /// Opens one of the primary screens ("Screens" group).
    Screen,
    /// Does something ("Commands" group).
    Action,
}

/// Whether a command can run yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Availability {
    /// Listed and dispatched.
    Ready,
    /// Reserved for a later wave: hidden from the palette and menus until it ships.
    Planned,
    /// Works through its shortcut but is not offered in the palette (opening the palette itself).
    ShortcutOnly,
}

/// One registry row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandSpec {
    pub id: CommandId,
    pub icon: LucideIcon,
    pub kind: CommandKind,
    pub availability: Availability,
}

const fn screen(id: CommandId, icon: LucideIcon) -> CommandSpec {
    CommandSpec { id, icon, kind: CommandKind::Screen, availability: Availability::Ready }
}

const fn action(id: CommandId, icon: LucideIcon, availability: Availability) -> CommandSpec {
    CommandSpec { id, icon, kind: CommandKind::Action, availability }
}

use Availability::{Ready, ShortcutOnly};
use CommandId as C;
use LucideIcon as I;

/// Every command, in the order the palette lists them.
pub const COMMANDS: &[CommandSpec] = &[
    screen(C::GoTimeline, I::Activity),
    screen(C::GoKnowledge, I::BookOpen),
    screen(C::GoAgents, I::Users),
    screen(C::GoPersonas, I::UserCheck),
    screen(C::GoMindGraph, I::Share2),
    screen(C::GoReview, I::GraduationCap),
    screen(C::GoInsights, I::ChartColumn),
    screen(C::GoJournal, I::NotebookPen),
    screen(C::GoJourney, I::Compass), // WS4
    screen(C::GoArena, I::Swords),
    screen(C::GoTasks, I::ListChecks), // D9
    screen(C::GoRules, I::Zap), action(C::NewRule, I::Plus, Ready), action(C::PauseRules, I::Pause, Ready), // if-then posts
    screen(C::GoAlchemy, I::FlaskConical), action(C::NewAlchemy, I::FlaskConical, Ready), // alchemy
    screen(C::GoPublications, I::Library), action(C::NewPublication, I::BookOpen, Ready), screen(C::GoTextStudio, I::Layers), screen(C::GoCanvas, I::Map), // publications; the Text studio place; research canvases
    screen(C::GoVersions, I::RotateCcwClock), screen(C::GoFrames, I::LayoutGrid), // immutable posts; the Frames screen
    action(C::ThinkItThrough, I::LayoutGrid, Ready), action(C::FrameEisenhower, I::LayoutGrid, Ready), action(C::FrameSixHats, I::LayoutGrid, Ready), action(C::FrameDecisionMatrix, I::LayoutGrid, Ready), action(C::FrameZwickyBox, I::LayoutGrid, Ready), action(C::FrameProductiveThinking, I::LayoutGrid, Ready), action(C::FrameInversion, I::LayoutGrid, Ready), action(C::FrameSbi, I::LayoutGrid, Ready), action(C::FrameOodaLoop, I::LayoutGrid, Ready), action(C::FrameConflictResolution, I::LayoutGrid, Ready), action(C::FrameLadderOfInference, I::LayoutGrid, Ready), action(C::FrameAbstractionLadder, I::LayoutGrid, Ready), action(C::FrameIceberg, I::LayoutGrid, Ready), action(C::FrameMintoPyramid, I::LayoutGrid, Ready), action(C::FrameSecondOrder, I::LayoutGrid, Ready), action(C::FrameImpactEffort, I::LayoutGrid, Ready), action(C::FrameHardChoice, I::LayoutGrid, Ready), action(C::FrameSpeedOrQuality, I::LayoutGrid, Ready), action(C::FrameCynefin, I::LayoutGrid, Ready), action(C::FrameIssueTree, I::LayoutGrid, Ready), action(C::FrameFirstPrinciples, I::LayoutGrid, Ready), action(C::FrameIshikawa, I::LayoutGrid, Ready), action(C::FrameConnectionCircles, I::LayoutGrid, Ready), action(C::FrameBalancingLoop, I::LayoutGrid, Ready), action(C::FrameReinforcingLoop, I::LayoutGrid, Ready), action(C::FrameConceptMap, I::LayoutGrid, Ready), // frames
    screen(C::GoSearch, I::Search), // Q4
    action(C::NewThread, I::MessageSquarePlus, Ready),
    action(C::NewNote, I::StickyNote, Ready),
    action(C::ImportFile, I::FileUp, Ready),
    action(C::OpenInbox, I::Inbox, Ready),
    action(C::NewAgent, I::UserPlus, Ready),
    action(C::NewAgentFromDescription, I::WandSparkles, Ready),
    action(C::CreateNetwork, I::Boxes, Ready),
    action(C::SwitchNetwork, I::ChevronsUpDown, Ready), action(C::ManageNetworks, I::Network, Ready), // U-59
    action(C::SwitchPersona, I::Repeat, Ready),
    action(C::PinThread, I::Pin, Ready),
    action(C::OpenSettings, I::Settings, Ready),
    action(C::OpenAppearance, I::Palette, Ready), action(C::SupportSimulacra, I::Heart, Ready),
    action(C::ToggleSidebar, I::PanelLeft, Ready), action(C::GoBack, I::ArrowLeft, Ready), action(C::GoForward, I::ArrowRight, Ready), // P17
    action(C::ToggleRightSidebar, I::PanelRight, Ready),
    action(C::ShowShortcuts, I::Keyboard, Ready),
    action(C::OpenPalette, I::Search, ShortcutOnly),
    action(C::OpenCommands, I::Command, ShortcutOnly),
    action(C::ReplayWelcome, I::Compass, Ready), action(C::ScreenGuide, I::HelpCircle, Ready), action(C::ShowGuides, I::Lightbulb, Ready),
    action(C::SemanticSearch, I::Sparkles, Ready),
    action(C::FindSimilar, I::Compass, Ready),
    action(C::LearnPost, I::GraduationCap, Ready),
    action(C::NewConnectionMap, I::Share2, Ready),
    action(C::PostActions, I::WandSparkles, Ready),
    action(C::ToggleOutline, I::ListTree, Ready), action(C::FocusPosts, I::Keyboard, Ready), // P14
    action(C::InsightsOverview, I::Gauge, Ready), action(C::InsightsNetwork, I::Network, Ready), action(C::InsightsSets, I::Layers, Ready),
    action(C::InsightsSymmetry, I::GitBranch, Ready), action(C::InsightsCategories, I::GitCompareArrows, Ready), action(C::InsightsEmbedding, I::Compass, Ready), action(C::InsightsActivity, I::Clock, Ready),
    action(C::ImageIdeas, I::ImagePlus, Ready),
    action(C::NewJournalEntry, I::Feather, Ready), action(C::LogMood, I::HeartPulse, Ready), action(C::StartFocus, I::Timer, Ready), action(C::NewTimeCapsule, I::Mail, Ready),
    action(C::InsightsCalibration, I::ChartScatter, Ready), action(C::InsightsTensions, I::Zap, Ready), action(C::ResolveDuePredictions, I::CalendarClock, Ready), action(C::ShowArgumentMap, I::Waypoints, Ready), // sb E1
    action(C::NewDebate, I::Swords, Ready), action(C::NewThoughtExperiment, I::FlaskConical, Ready), action(C::DebateOpenThought, I::Scale, Ready), action(C::ExperimentOpenThought, I::FlaskConical, Ready), // sb F1
    action(C::OpenCollection, I::Bookmark, Ready), action(C::BookmarkPost, I::BookmarkCheck, Ready), action(C::ExportBundle, I::Package, Ready), action(C::EncryptedSnapshot, I::LockKeyhole, Ready), action(C::RestoreSnapshot, I::ArchiveRestore, Ready), // sb F2
    action(C::InsightsTimeline, I::Activity, Ready), action(C::InsightsDiversity, I::Shuffle, Ready), action(C::InsightsReadability, I::BookOpen, Ready), // sb F3
    action(C::ScheduledPosts, I::CalendarClock, Ready), action(C::OpenTrash, I::Trash, Ready), // Y4; U-09
    action(C::SymbolKey, I::BookOpen, Ready), action(C::MigrationReview, I::ListChecks, Ready), // S9, S16
    action(C::NewVoiceNote, I::Mic, Ready), action(C::NewDrawing, I::PenTool, Ready), action(C::OpenQuestions, I::HelpCircle, Ready), // N11, N12, N18
    action(C::OpenDocs, I::BookOpenText, Ready), action(C::SearchDocs, I::Search, Ready), // WS6
    action(C::JourneyQuests, I::Waypoints, Ready), action(C::JourneyCabinet, I::Trophy, Ready), action(C::JourneyForest, I::Sprout, Ready), // WS4
    action(C::PomodoroToggle, I::Timer, Ready), action(C::PomodoroSkip, I::ArrowRight, Ready), action(C::PomodoroVoid, I::CircleStop, Ready),
    action(C::WorkspaceWrite, I::PenLine, Ready), action(C::WorkspaceThink, I::Lightbulb, Ready), action(C::WorkspaceShape, I::Shapes, Ready), action(C::WorkspaceMap, I::Map, Ready), action(C::WorkspaceKnow, I::BookOpen, Ready), action(C::WorkspaceAgents, I::Bot, Ready), action(C::WorkspacePublish, I::Send, Ready), action(C::WorkspaceAutomate, I::Zap, Ready), action(C::NewWorkspace, I::Plus, Ready), // workspaces
];

/// The registry row of `id`.
pub fn spec(id: CommandId) -> &'static CommandSpec {
    COMMANDS.iter().find(|spec| spec.id == id).expect("every CommandId has a registry row")
}

impl CommandSpec {
    /// Whether the palette offers this command.
    pub fn is_listed(&self) -> bool {
        self.availability == Availability::Ready
    }

    /// Whether the command does something when dispatched.
    pub fn is_runnable(&self) -> bool {
        self.availability != Availability::Planned
    }

    /// Locale key of the title.
    pub fn title_key(&self) -> String {
        format!("{TITLE_KEY_PREFIX}{}", self.id.wire_key())
    }

    /// Localized title.
    pub fn title(&self) -> String {
        let key = self.title_key();
        t!(key.as_str()).to_string()
    }

    /// Localized, comma-separated search keywords.
    pub fn keywords(&self) -> String {
        let key = format!("{}{KEYWORDS_KEY_SUFFIX}", self.title_key());
        t!(key.as_str()).to_string()
    }
}
