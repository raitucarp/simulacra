//! One-shot actions offered by the settings window, each routed by a stable command id (the
//! command palette can run the same ids).

/// An action button in the settings window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SettingsCommand {
    /// Takes the first-run tour again.
    ReplayWelcome,
    /// Brings every visual guide back.
    ShowGuides,
    /// Re-embeds every post and document with the current model.
    ReindexEmbeddings,
    /// Stops the indexing that is running (sb B3).
    CancelReindex,
    OpenDatabaseFolder,
    OpenMediaFolder,
    /// Writes a copy of the vault next to it.
    Backup,
    /// Opens the export bundle dialog (sb F2).
    Export,
    /// Forgets the cached illustration and avatar rasters.
    ClearCaches,
    /// Opens the keyboard shortcut sheet.
    OpenKeymap,
    /// Puts every preference back to its default.
    ResetAll,
    /// sb F2: seals the whole vault with a passphrase; restores a sealed snapshot.
    EncryptedSnapshot,
    RestoreSnapshot,
    /// WS1: copies the developer API token, makes a new one, opens the API explorer.
    CopyDevApiToken,
    RegenerateDevApiToken,
    OpenDevApiExplorer,
    /// WS4: forgets all Journey progress (Settings › Journey).
    ResetJourney,
    /// U-59: opens Manage networks (rename, move content, merge, delete).
    ManageNetworks,
    /// U-59: "What should we call you?": the name and handle of the user's own profile.
    YourName,
}

impl SettingsCommand {
    /// Every command.
    pub const ALL: [SettingsCommand; 19] = [
        Self::ReplayWelcome, Self::ShowGuides, Self::ReindexEmbeddings, Self::CancelReindex, Self::OpenDatabaseFolder, Self::OpenMediaFolder,
        Self::Backup, Self::Export, Self::ClearCaches, Self::OpenKeymap, Self::ResetAll, Self::EncryptedSnapshot, Self::RestoreSnapshot,
        Self::CopyDevApiToken, Self::RegenerateDevApiToken, Self::OpenDevApiExplorer, Self::ResetJourney, Self::ManageNetworks, Self::YourName,
    ];

    /// Stable command id.
    pub const fn id(self) -> &'static str {
        match self {
            Self::ReplayWelcome => "onboarding.replay",
            Self::ShowGuides => "guides.show",
            Self::ReindexEmbeddings => "embeddings.reindex",
            Self::CancelReindex => "embeddings.cancel",
            Self::OpenDatabaseFolder => "data.open_database_folder",
            Self::OpenMediaFolder => "data.open_media_folder",
            Self::Backup => "data.backup",
            Self::Export => "data.export",
            Self::ClearCaches => "data.clear_caches",
            Self::OpenKeymap => "keymap.open",
            Self::ResetAll => "settings.reset_all",
            Self::EncryptedSnapshot => "data.snapshot",
            Self::RestoreSnapshot => "data.restore",
            Self::CopyDevApiToken => "devapi.copy_token",
            Self::RegenerateDevApiToken => "devapi.regenerate_token",
            Self::OpenDevApiExplorer => "devapi.open_explorer",
            Self::ResetJourney => "journey.reset",
            Self::ManageNetworks => "networks.manage",
            Self::YourName => "identity.name",
        }
    }

    /// The command with `id`.
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|command| command.id() == id)
    }

    /// Whether the button is drawn as destructive (and asks for a second click).
    pub const fn is_destructive(self) -> bool {
        matches!(self, Self::ResetAll | Self::ResetJourney)
    }
}
