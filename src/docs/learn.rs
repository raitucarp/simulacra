//! The "Learn more" table: what each link is about and the page (and section) it opens. A test
//! checks every target against the bundle.

/// Expands a `Topic => "slug#anchor"` table into the topic enum, `ALL` and `target()`.
macro_rules! learn_topics {
    ($($(#[$doc:meta])* $topic:ident => $target:literal),* $(,)?) => {
        /// Something in the app that a page of the docs explains.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum LearnTopic {
            $($(#[$doc])* $topic,)*
        }

        impl LearnTopic {
            pub const ALL: &'static [LearnTopic] = &[$(LearnTopic::$topic,)*];

            /// The page, and the section after a `#`.
            pub const fn target(self) -> &'static str {
                match self {
                    $(LearnTopic::$topic => $target,)*
                }
            }
        }
    };
}

learn_topics! {
    // Places (their menus and empty states).
    Timeline => "guides/posts/timeline",
    Vault => "guides/vault",
    Agents => "guides/agents",
    MindGraph => "guides/mind-graph",
    Review => "guides/review",
    Insights => "guides/insights",
    Journal => "guides/journal",
    Journey => "guides/journey",
    Arena => "guides/arena",
    Tasks => "guides/tasks",
    Rules => "guides/rules",
    Canvas => "guides/canvas",
    Alchemy => "guides/alchemy",
    TextStudio => "guides/text-studio",
    Frames => "guides/frames",
    Publications => "guides/publications",
    Versions => "guides/versions",
    Search => "guides/search",
    // Empty states.
    Beliefs => "guides/thinking/agent-beliefs",
    Calibration => "guides/insights/calibration",
    Tensions => "guides/insights/tensions",
    ArgumentMap => "guides/thinking/argument-maps",
    Saved => "guides/post-tools/bookmarks-and-collections",
    Networks => "guides/networks",
    // Settings categories.
    SettingsGeneral => "guides/settings/general",
    SettingsAppearance => "guides/appearance",
    SettingsWriting => "guides/settings/reading-writing",
    SettingsAi => "guides/settings/ai-and-models",
    SettingsEmbeddings => "guides/settings/embeddings",
    SettingsImages => "guides/settings/images",
    SettingsAgents => "guides/settings/agents-and-simulation",
    SettingsLearning => "guides/settings/learning",
    SettingsJourney => "guides/settings/journey",
    SettingsImport => "guides/settings/import",
    SettingsPrivacy => "guides/settings/privacy-and-data",
    SettingsNotifications => "guides/settings/notifications",
    SettingsShortcuts => "guides/settings/shortcuts-and-advanced",
    SettingsCode => "guides/settings/code",
    SettingsSymbols => "guides/posts/symbols",
    SettingsIconSets => "guides/appearance/icon-sets",
    SettingsAbout => "guides/settings/about",
    // Settings rows.
    Credentials => "guides/settings/credentials",
    Spending => "guides/agents/spend",
    MeaningSearch => "guides/search/meaning-search",
    AutonomousLoop => "guides/agents/autonomous-loop",
    Snapshots => "guides/data/snapshots",
    Export => "guides/data/export",
    Backups => "guides/data/storage-and-backups",
    JournalPrivacy => "guides/journal/privacy",
    FeedBudget => "guides/views/finite-feed",
    AtomicNotes => "guides/thinking/atomic-notes",
    Readability => "guides/insights/readability",
    SpacedRepetition => "concepts/spaced-repetition",
    Keyboard => "guides/shell/keyboard",
    Language => "guides/shell/language",
}

impl LearnTopic {
    /// The page's slug.
    pub fn slug(self) -> &'static str {
        self.target().split('#').next().unwrap_or_default()
    }

    /// The section of the page, when the topic names one.
    pub fn anchor(self) -> Option<&'static str> {
        self.target().split_once('#').map(|(_, anchor)| anchor)
    }

    /// Stable name, for element ids.
    pub fn key(self) -> String {
        format!("{self:?}").to_lowercase()
    }
}
