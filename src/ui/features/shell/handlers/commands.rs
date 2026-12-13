//! The one dispatcher of registry commands: shortcuts (the keymap's `RunCommand` action),
//! the palette, the sidebar and its "New" menu all end up in [`AppView::run_command`].

use super::super::view::AppView;
use crate::state::NavigationTab;
use crate::ui::features::command_palette::{spec, CommandId, PaletteMode};
use crate::ui::features::settings::SettingsTab;
use crate::ui::keymap::RunCommand;
use gpui_kit::*;

impl AppView {
    /// Root listener of the keymap's [`RunCommand`] action.
    pub(in crate::ui::features::shell) fn on_run_command(&mut self, action: &RunCommand, window: &mut Window, cx: &mut Context<Self>) {
        self.run_command(action.0, window, cx);
    }

    /// Runs `id`; planned commands do nothing until a later wave implements them.
    pub(crate) fn run_command(&mut self, id: CommandId, window: &mut Window, cx: &mut Context<Self>) {
        if !spec(id).is_runnable() { return; }
        crate::devapi::hooks::command_run(id.wire_key()); // WS1: reported to developer API subscribers
        match id {
            CommandId::GoTimeline => self.select_nav(NavigationTab::Timeline, window, cx),
            CommandId::GoKnowledge => self.select_nav(NavigationTab::Knowledge, window, cx),
            CommandId::GoAgents => self.select_nav(NavigationTab::AgentLab, window, cx),
            CommandId::GoPersonas => self.select_nav(NavigationTab::PersonaLab, window, cx),
            CommandId::GoMindGraph => self.select_nav(NavigationTab::MindGraph, window, cx),
            CommandId::GoReview => self.select_nav(NavigationTab::Review, window, cx), CommandId::GoTasks => self.select_nav(NavigationTab::Tasks, window, cx), CommandId::GoSearch => self.select_nav(NavigationTab::Search, window, cx), CommandId::GoVersions => self.select_nav(NavigationTab::Versions, window, cx), CommandId::GoFrames => self.select_nav(NavigationTab::Frames, window, cx), // D9, Q4; immutable posts; the Frames screen
            CommandId::GoRules | CommandId::NewRule | CommandId::PauseRules => self.run_rules_command(id, window, cx), CommandId::GoPublications => self.go_publications(window, cx), CommandId::NewPublication => self.new_publication(Vec::new(), window, cx), CommandId::GoTextStudio => self.select_nav(NavigationTab::TextStudio, window, cx), CommandId::GoCanvas => self.select_nav(NavigationTab::Canvas, window, cx), CommandId::GoAlchemy | CommandId::NewAlchemy => self.run_alchemy_command(id, window, cx), // alchemy; if-then posts; publications
            CommandId::NewThread => self.new_thread(window, cx), CommandId::ThinkItThrough | CommandId::FrameEisenhower | CommandId::FrameSixHats | CommandId::FrameDecisionMatrix | CommandId::FrameZwickyBox | CommandId::FrameProductiveThinking | CommandId::FrameInversion | CommandId::FrameSbi | CommandId::FrameOodaLoop | CommandId::FrameConflictResolution | CommandId::FrameLadderOfInference | CommandId::FrameAbstractionLadder | CommandId::FrameIceberg | CommandId::FrameMintoPyramid | CommandId::FrameSecondOrder | CommandId::FrameImpactEffort | CommandId::FrameHardChoice | CommandId::FrameSpeedOrQuality | CommandId::FrameCynefin | CommandId::FrameIssueTree | CommandId::FrameFirstPrinciples | CommandId::FrameIshikawa | CommandId::FrameConnectionCircles | CommandId::FrameBalancingLoop | CommandId::FrameReinforcingLoop | CommandId::FrameConceptMap => self.run_frame_command(id, window, cx), // frames
            CommandId::WorkspaceWrite | CommandId::WorkspaceThink | CommandId::WorkspaceShape | CommandId::WorkspaceMap | CommandId::WorkspaceKnow | CommandId::WorkspaceAgents | CommandId::WorkspacePublish | CommandId::WorkspaceAutomate | CommandId::NewWorkspace => self.run_workspace_command(id, window, cx),
            CommandId::NewNote => self.open_quick_capture(window, cx), CommandId::ImportFile => self.pick_import_files(window, cx),
            CommandId::OpenInbox => self.open_inbox(window, cx),
            CommandId::NewAgent => self.open_forge_new(window, cx), CommandId::NewAgentFromDescription => self.open_conjure_command(window, cx),
            CommandId::CreateNetwork => self.open_create_network(window, cx),
            CommandId::SwitchNetwork => self.toggle_workspace(window, cx), CommandId::ManageNetworks => self.on_data_event(crate::ui::features::data::DataEvent::Networks(crate::ui::features::networks::NetworksEvent::Open), window, cx), // U-59
            CommandId::SwitchPersona => self.switch_persona(window, cx), CommandId::GoBack => self.go_back(window, cx), CommandId::GoForward => self.go_forward(window, cx), // P17
            CommandId::PinThread => self.pin_open_thread(window, cx),
            CommandId::OpenSettings => self.open_settings_tab(SettingsTab::General, window, cx), CommandId::OpenAppearance => self.open_settings_tab(SettingsTab::Appearance, window, cx), CommandId::SupportSimulacra => self.open_settings_tab(SettingsTab::About, window, cx),
            CommandId::ToggleSidebar => self.toggle_left_sidebar(window, cx), CommandId::ToggleRightSidebar => self.toggle_right_sidebar(window, cx),
            CommandId::ShowShortcuts => self.toggle_shortcut_sheet(window, cx),
            CommandId::OpenPalette => self.open_palette(PaletteMode::Everything, window, cx),
            CommandId::OpenCommands => self.open_palette(PaletteMode::Commands, window, cx),
            CommandId::ScreenGuide => self.toggle_screen_guide(window, cx), CommandId::ShowGuides => self.show_guides_again(window, cx),
            CommandId::ReplayWelcome => self.replay_welcome(window, cx), CommandId::OpenCollection | CommandId::BookmarkPost | CommandId::ExportBundle | CommandId::EncryptedSnapshot | CommandId::RestoreSnapshot | CommandId::ScheduledPosts | CommandId::OpenTrash | CommandId::SymbolKey | CommandId::MigrationReview | CommandId::NewVoiceNote | CommandId::NewDrawing | CommandId::OpenQuestions => self.run_data_command(id, window, cx), // sb F2, N11, N12, N18, Y4, S9, S16
            CommandId::SemanticSearch => self.open_palette(PaletteMode::Semantic, window, cx), CommandId::OpenDocs | CommandId::SearchDocs => self.open_docs(id == CommandId::SearchDocs, window, cx), // WS6
            CommandId::FindSimilar => self.find_similar_to_open_thought(window, cx),
            CommandId::LearnPost => self.learn_focused_post(window, cx),
            CommandId::NewConnectionMap => self.open_review_tab_picker(crate::ui::features::review::PickerMode::Map, window, cx),
            CommandId::PostActions => self.open_actions_for_open_thought(window, cx),
            CommandId::ToggleOutline => self.toggle_inspector_outline(window, cx), CommandId::ImageIdeas => self.open_image_ideas_command(window, cx), CommandId::FocusPosts => self.focus_posts(window, cx), // P14
            CommandId::GoInsights | CommandId::InsightsOverview | CommandId::InsightsNetwork | CommandId::InsightsSets
            | CommandId::InsightsSymmetry | CommandId::InsightsCategories | CommandId::InsightsEmbedding | CommandId::InsightsActivity | CommandId::InsightsTimeline | CommandId::InsightsDiversity | CommandId::InsightsReadability => self.open_insights(id, window, cx), // sb F3: lens views
            CommandId::GoJourney | CommandId::JourneyQuests | CommandId::JourneyCabinet | CommandId::JourneyForest | CommandId::PomodoroToggle | CommandId::PomodoroSkip | CommandId::PomodoroVoid => self.run_journey_command(id, window, cx), // WS4
            CommandId::GoJournal | CommandId::NewJournalEntry | CommandId::LogMood | CommandId::StartFocus | CommandId::NewTimeCapsule => self.open_journal(id, window, cx),
            CommandId::InsightsCalibration | CommandId::InsightsTensions | CommandId::ResolveDuePredictions | CommandId::ShowArgumentMap => self.run_thinking_command(id, window, cx), CommandId::GoArena | CommandId::NewDebate | CommandId::NewThoughtExperiment | CommandId::DebateOpenThought | CommandId::ExperimentOpenThought => self.open_arena(id, window, cx), // sb F1
        }
    }

    /// The Rules screen's commands (if-then posts).
    fn run_rules_command(&mut self, id: CommandId, window: &mut Window, cx: &mut Context<Self>) {
        match id {
            CommandId::NewRule => self.new_rule(None, window, cx),
            CommandId::PauseRules => self.toggle_rules_pause(window, cx),
            _ => self.select_nav(NavigationTab::Rules, window, cx),
        }
    }

    /// Opens the settings modal on `tab`.
    pub(crate) fn open_settings_tab(&mut self, tab: SettingsTab, window: &mut Window, cx: &mut Context<Self>) {
        if !self.chrome.is_settings_open {
            self.toggle_settings(window, cx);
        }
        self.select_settings_tab(tab, window, cx);
    }
}
