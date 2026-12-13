//! Typed keys of the SQLite `settings` table (no stringly-typed keys outside this file).

/// Generates [`SettingKey`] from one `Variant => "stored key"` table.
macro_rules! setting_keys {
    ($($(#[$doc:meta])* $variant:ident => $key:literal),* $(,)?) => {
        /// Every row key the app reads or writes in the `settings` table.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum SettingKey {
            $($(#[$doc])* $variant,)*
        }

        impl SettingKey {
            /// Every key, in declaration order.
            pub const ALL: &'static [SettingKey] = &[$(SettingKey::$variant,)*];

            /// The key as stored in the `settings` table.
            pub const fn as_str(self) -> &'static str {
                match self {
                    $(SettingKey::$variant => $key,)*
                }
            }

            /// The typed key for a stored key string.
            pub fn from_key(key: &str) -> Option<Self> {
                Self::ALL.iter().copied().find(|candidate| candidate.as_str() == key)
            }
        }
    };
}

setting_keys! {
    /// Active network selection.
    ActiveNetwork => "active_network_id",
    /// Active authoring profile.
    ActiveProfile => "active_profile_id",
    /// Legacy global autonomous-scheduler switch; migrated into
    /// `preferences.agents.autonomous_posting` on first load, then removed.
    SchedulerEnabled => "scheduler_enabled",
    /// LLM provider identifier, credentials, model and sampling settings.
    LlmProvider => "llm_provider",
    LlmApiKey => "llm_api_key",
    LlmModel => "llm_model",
    LlmEndpoint => "llm_endpoint",
    LlmTemperature => "llm_temperature",
    LlmMaxTokens => "llm_max_tokens",
    /// JSON array of stored credentials (provider/service keys referenced by agents).
    Credentials => "llm.credentials",
    /// Active palette id (bundled or custom).
    ThemePresetId => "theme.preset_id",
    /// Partial palette JSON applied over the active palette.
    ThemeOverrides => "theme.overrides",
    /// JSON array of the user's custom palettes.
    ThemeCustomPalettes => "theme.custom_palettes",
    /// Spacing density, type scale, radius scale and interface font family.
    ThemeDensity => "theme.density",
    ThemeTypeScale => "theme.type_scale",
    ThemeRadiusScale => "theme.radius_scale",
    ThemeFontFamily => "theme.font_family",
    /// Appearance mode (`dark`, `light` or `system`) and the preferred palette of each mode.
    ThemeAppearance => "theme.appearance_mode",
    ThemeDarkPalette => "theme.dark_palette_id",
    ThemeLightPalette => "theme.light_palette_id",
    /// In-progress Agent Forge draft (JSON from `AgentDraft::to_autosave`).
    ForgeAutosave => "forge.autosave",
    /// U-02: JSON of the saved drafts, one per place they were written (`domain::drafts`).
    SavedDrafts => "drafts.saved",
    /// Whether Mnemo the guide owl is hidden in the Agent Forge (`true` / `false`).
    ForgeHideGuide => "forge.hide_guide",
    /// Whether the first-run welcome was completed or skipped (`true` / `false`).
    OnboardingDone => "onboarding.done",
    /// JSON array of the guide cards the user put away (`ui::features::guides`).
    GuidesDismissed => "guides.dismissed",
    /// JSON map of resizable layout id to its saved panel sizes (logical pixels).
    PanelLayouts => "ui.panel_layouts",
    /// JSON array of the seed profile ids the user deleted (never re-seeded).
    DismissedSeeds => "seeds.dismissed",
    /// Typed preferences, one JSON row per settings category (`domain::preferences`).
    /// The Insights page's view, filter and display choices (JSON, sb D2).
    InsightsState => "insights.state",
    /// What the emoji picker remembers: recent emoji and the skin tone (JSON, epic R).
    EmojiPicker => "emoji.picker",
    /// What the composer's symbol picker remembers: the recent symbols (JSON, S5).
    SymbolPicker => "symbols.picker",
    /// N4: what the feed showed today and the answer to its closing card (JSON).
    FeedDay => "feed.day",
    /// The user's symbol key: what each custom symbol means (JSON, S9).
    SymbolKey => "symbols.key",
    /// The day the monthly migration review was last finished (`YYYY-MM-DD`, S16).
    MigrationReviewed => "symbols.review_last",
    PrefsGeneral => "preferences.general",
    PrefsAppearance => "preferences.appearance",
    PrefsWriting => "preferences.writing",
    PrefsAi => "preferences.ai",
    PrefsEmbeddings => "preferences.embeddings",
    PrefsImages => "preferences.images",
    PrefsAgents => "preferences.agents",
    PrefsLearning => "preferences.learning",
    /// WS4: Settings › Journey.
    PrefsJourney => "preferences.journey",
    PrefsImport => "preferences.import",
    PrefsPrivacy => "preferences.privacy",
    PrefsNotifications => "preferences.notifications",
    /// P4: Settings › Code (off by default; never carried by an export).
    PrefsCode => "preferences.code",
    PrefsAdvanced => "preferences.advanced",
    /// Pre-palette serialized `ThemeTokens`; migrated on load, then removed.
    LegacyThemeTokens => "theme_tokens",
    /// sb A2: JSON of the left sidebar's width preference, collapsed sections, pins and recents.
    SidebarNavigation => "ui.sidebar_navigation",
    /// sb A2: JSON of the command palette's recently and frequently opened items.
    PaletteHistory => "ui.palette_history",
    /// sb B3: JSON of today's embedding requests and estimated tokens (the daily AI budget).
    EmbeddingUsage => "embeddings.usage",
    /// sb C2: how the thread inspector shows a thread (`cards` or `outline`).
    InspectorMode => "ui.inspector_mode",
    /// P19: whether the inspector's Properties part is open (`true` / `false`; unset: open when the post has some).
    InspectorProperties => "ui.inspector_properties",
    /// W8: JSON of the view chosen per thread and per profile (`domain::views::memory`).
    ViewChoices => "ui.view_choices",
    /// Q5: JSON of the saved searches.
    SavedSearches => "search.saved",
    /// P1: JSON of the runtimes the last detection found (`domain::code::RuntimeCache`).
    CodeRuntimes => "code.runtimes",
    /// JSON of the title bar's workspaces and what each remembers (`ui::features::workspaces`).
    Workspaces => "ui.workspaces",
    /// JSON map of network id to when it was last opened (Manage networks).
    NetworksLastUsed => "networks.last_used",
}
