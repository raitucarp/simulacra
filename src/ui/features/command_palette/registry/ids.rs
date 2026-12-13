//! [`CommandId`]: every command the shell can run, with the stable wire key that names it in
//! the palette history and in the locale files.

/// Expands a `Variant => "wire_key"` table into the command enum, `ALL` and `wire_key()`.
macro_rules! command_ids {
    ($($(#[$doc:meta])* $variant:ident => $key:literal),* $(,)?) => {
        /// A command the shell dispatches (from the palette, a shortcut, a menu or a button).
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum CommandId {
            $($(#[$doc])* $variant,)*
        }

        impl CommandId {
            /// Every command, in declaration order.
            pub const ALL: &'static [CommandId] = &[$(CommandId::$variant,)*];

            /// Stable identifier: persisted in the palette history and used in locale keys.
            /// Never rename one; add a new command instead.
            pub const fn wire_key(self) -> &'static str {
                match self {
                    $(CommandId::$variant => $key,)*
                }
            }

            /// The command whose [`Self::wire_key`] is `key`.
            pub fn from_wire_key(key: &str) -> Option<Self> {
                Self::ALL.iter().copied().find(|id| id.wire_key() == key)
            }
        }
    };
}

command_ids! {
    /// Screens of the primary navigation.
    GoTimeline => "go_timeline", GoBack => "go_back", GoForward => "go_forward", // the second and third: P17, through the places visited
    GoKnowledge => "go_knowledge",
    GoAgents => "go_agents",
    GoPersonas => "go_personas",
    GoMindGraph => "go_mind_graph",
    /// sb C1: the Review page (learning commands below, sb C1b).
    GoReview => "go_review",
    /// Creation ("New" menu).
    NewThread => "new_thread",
    /// Quick capture of a note into the Inbox.
    NewNote => "new_note",
    /// Imports any file through the import sheet.
    ImportFile => "import_file",
    /// The timeline filtered to captured posts.
    OpenInbox => "open_inbox",
    NewAgent => "new_agent", NewAgentFromDescription => "new_agent_from_description", // the second: a prompt becomes a previewed agent or panel
    CreateNetwork => "create_network",
    /// Identity and network.
    SwitchNetwork => "switch_network", ManageNetworks => "manage_networks", // the second: rename, move content, merge, delete (U-59)
    SwitchPersona => "switch_persona",
    /// Pins or unpins the thread open in the inspector.
    PinThread => "pin_thread",
    /// Preferences.
    OpenSettings => "open_settings",
    OpenAppearance => "open_appearance", SupportSimulacra => "support_simulacra", // the second: Settings › About
    /// Window chrome.
    ToggleSidebar => "toggle_sidebar",
    ToggleRightSidebar => "toggle_right_sidebar",
    ShowShortcuts => "show_shortcuts",
    OpenPalette => "open_palette",
    OpenCommands => "open_commands",
    ReplayWelcome => "replay_welcome",
    /// sb B3: the palette in semantic mode, and "find similar" for the open thought.
    SemanticSearch => "semantic_search",
    FindSimilar => "find_similar",
    /// sb C1b: learn the thought open in the inspector; a new connection map.
    LearnPost => "learn_post",
    NewConnectionMap => "new_connection_map",
    /// sb C2: the actions sheet on the open thought, and the inspector's outline view.
    PostActions => "post_actions",
    ToggleOutline => "toggle_outline", FocusPosts => "focus_posts", // the second: P14, the keyboard to the stream's open post
    /// sb D2: the Insights page and each of its views.
    GoInsights => "go_insights",
    InsightsOverview => "insights_overview",
    InsightsNetwork => "insights_network",
    InsightsSets => "insights_sets",
    InsightsSymmetry => "insights_symmetry",
    InsightsCategories => "insights_categories",
    InsightsEmbedding => "insights_embedding",
    InsightsActivity => "insights_activity",
    /// sb D3: image ideas for an avatar (the Forge draft, the roster selection or you).
    ImageIdeas => "image_ideas",
    /// sb E3: the Journal page and its quick starts.
    GoJournal => "go_journal",
    NewJournalEntry => "new_journal_entry",
    LogMood => "log_mood",
    StartFocus => "start_focus",
    NewTimeCapsule => "new_time_capsule",
    /// sb E1: the Calibration and Tensions views, resolving due predictions, the argument map.
    InsightsCalibration => "insights_calibration",
    InsightsTensions => "insights_tensions",
    ResolveDuePredictions => "resolve_due_predictions",
    ShowArgumentMap => "show_argument_map",
    /// sb F1: the Arena page, a new debate or experiment, and either on the open thought.
    GoArena => "go_arena",
    /// D9: the Tasks page.
    GoTasks => "go_tasks",
    GoRules => "go_rules", NewRule => "new_rule", PauseRules => "pause_rules", GoVersions => "go_versions", GoFrames => "go_frames", // if-then posts; immutable posts; the Frames screen
    GoAlchemy => "go_alchemy", NewAlchemy => "new_alchemy", GoPublications => "go_publications", NewPublication => "new_publication", GoTextStudio => "go_text_studio", GoCanvas => "go_canvas", // alchemy: the bench and its recipes; publications; the Text studio place; research canvases
    ThinkItThrough => "think_it_through", FrameEisenhower => "frame_eisenhower", FrameSixHats => "frame_six_hats", FrameDecisionMatrix => "frame_decision_matrix", FrameZwickyBox => "frame_zwicky_box", FrameProductiveThinking => "frame_productive_thinking", FrameInversion => "frame_inversion", FrameSbi => "frame_sbi", FrameOodaLoop => "frame_ooda_loop", FrameConflictResolution => "frame_conflict_resolution", FrameLadderOfInference => "frame_ladder_of_inference", FrameAbstractionLadder => "frame_abstraction_ladder", FrameIceberg => "frame_iceberg", FrameMintoPyramid => "frame_minto_pyramid", FrameSecondOrder => "frame_second_order", FrameImpactEffort => "frame_impact_effort", FrameHardChoice => "frame_hard_choice", FrameSpeedOrQuality => "frame_speed_or_quality", FrameCynefin => "frame_cynefin", FrameIssueTree => "frame_issue_tree", FrameFirstPrinciples => "frame_first_principles", FrameIshikawa => "frame_ishikawa", FrameConnectionCircles => "frame_connection_circles", FrameBalancingLoop => "frame_balancing_loop", FrameReinforcingLoop => "frame_reinforcing_loop", FrameConceptMap => "frame_concept_map", // frames: the gallery, then one command per ready tool
    /// Q4: the Search page.
    GoSearch => "go_search",
    NewDebate => "new_debate",
    NewThoughtExperiment => "new_thought_experiment",
    DebateOpenThought => "debate_open_thought",
    ExperimentOpenThought => "experiment_open_thought",
    /// sb F2: the Saved view, bookmarking the open thought, the export bundle and snapshots.
    OpenCollection => "open_collection",
    BookmarkPost => "bookmark_post",
    ExportBundle => "export_bundle",
    EncryptedSnapshot => "encrypted_snapshot",
    RestoreSnapshot => "restore_snapshot",
    /// sb F3: the concept timeline, viewpoint diversity and readability views.
    InsightsTimeline => "insights_timeline",
    InsightsDiversity => "insights_diversity",
    InsightsReadability => "insights_readability",
    /// Y4: the scheduled queue.
    ScheduledPosts => "scheduled_posts", OpenTrash => "open_trash", // U-09: the Trash
    /// S9: the legend page of the symbols.
    SymbolKey => "symbol_key",
    /// S16: the monthly review of open tasks.
    MigrationReview => "migration_review",
    /// N11: a new voice note.
    NewVoiceNote => "new_voice_note",
    /// N12: a new drawing.
    NewDrawing => "new_drawing",
    /// N18: the page of every question still open.
    OpenQuestions => "open_questions",
    /// WS6: the in-app documentation, and its search box.
    OpenDocs => "open_docs",
    SearchDocs => "search_docs",
    /// Visual guides: the guide of the screen in front, and every guide again.
    ScreenGuide => "screen_guide",
    ShowGuides => "show_guides",
    /// WS4: the Journey screen and its tabs, and the Pomodoro.
    GoJourney => "go_journey",
    JourneyQuests => "journey_quests",
    JourneyCabinet => "journey_cabinet",
    JourneyForest => "journey_forest",
    PomodoroToggle => "pomodoro_toggle",
    PomodoroSkip => "pomodoro_skip",
    PomodoroVoid => "pomodoro_void",
    /// Workspaces: switch to each built-in workspace (Ctrl+Alt+1…8), and add one of your own.
    WorkspaceWrite => "workspace_write", WorkspaceThink => "workspace_think", WorkspaceShape => "workspace_shape", WorkspaceMap => "workspace_map",
    WorkspaceKnow => "workspace_know", WorkspaceAgents => "workspace_agents", WorkspacePublish => "workspace_publish", WorkspaceAutomate => "workspace_automate", NewWorkspace => "new_workspace",
}
