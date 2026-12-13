//! The information architecture: every category's grouped cards and the rows in each.
//! Preferences nothing reads yet are left out (see `held_back.rs`).

use super::commands::SettingsCommand as Cmd;
use super::rows::{DataFolder, EmbeddedPane as Pane, Note, SettingRow, SettingRow::*, ThemeScale};
use crate::domain::preferences::{
    AdvancedField as Adv, AgentField as Agt, CodeField, AiField as Ai, AppearanceField as App, EmbeddingField as Emb,
    GeneralField as Gen, ImageField as Img, ImportField as Imp, JourneyField as Jny, LearningField as Lrn, NotificationField as Ntf,
    PrivacyField, SettingField as F, WritingField as Wrt,
};
use crate::ui::features::settings::tabs::SettingsTab;

/// Prefix of every group title key.
const GROUP_KEY_PREFIX: &str = "prefs.group";

/// One card of a category: a titled list of rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SettingsGroup {
    /// Stable key inside the category.
    pub key: &'static str,
    pub rows: &'static [SettingRow],
}

impl SettingsGroup {
    /// i18n key of the card title.
    pub fn title_key(&self, tab: SettingsTab) -> String {
        format!("{GROUP_KEY_PREFIX}.{}.{}", tab.id(), self.key)
    }
}

const fn group(key: &'static str, rows: &'static [SettingRow]) -> SettingsGroup {
    SettingsGroup { key, rows }
}

const GENERAL: &[SettingsGroup] = &[
    group("language", &[Field(F::General(Gen::Language)), Field(F::General(Gen::DateFormat)), Field(F::General(Gen::TimeFormat)), Field(F::General(Gen::FirstWeekday))]),
    group("identity", &[Action(Cmd::YourName), Field(F::General(Gen::DefaultPersona)), Field(F::Import(Imp::Identity))]), // U-59, U-60: who you are and write as
    group("startup", &[Field(F::General(Gen::StartupScreen)), Action(Cmd::ReplayWelcome)]),
    group("networks", &[Action(Cmd::ManageNetworks)]), // U-59
];
const APPEARANCE: &[SettingsGroup] = &[
    group("reading", &[Theme(ThemeScale::Density), Theme(ThemeScale::FontSize), Field(F::Appearance(App::ReadingWidth)), Field(F::Appearance(App::ReducedMotion))]),
    group("guides", &[Field(F::Appearance(App::Guides)), Action(Cmd::ShowGuides)]),
    group("themes", &[Embedded(Pane::Themes)]),
    group("illustrations", &[Embedded(Pane::IllustrationPacks)]), // WS5
];
const WRITING: &[SettingsGroup] = &[
    group("posts", &[Field(F::Writing(Wrt::PostLengthLimit)), Field(F::Writing(Wrt::AutoArchive)), Field(F::Writing(Wrt::SymbolShorthand)), Field(F::Writing(Wrt::FeelingCheckins))]),
    group("drafts", &[Field(F::Writing(Wrt::AutosaveSeconds)), Field(F::Writing(Wrt::AtomicHints)), Field(F::Writing(Wrt::ReadabilityMeter))]), // U-02: autosave is real now
    group("feed", &[Field(F::Writing(Wrt::FeedBudget))]), // N4
    group("versions", &[Field(F::Writing(Wrt::ImmutablePosts)), Field(F::Writing(Wrt::AgentRevisions))]), // immutable posts
];
const AI: &[SettingsGroup] = &[
    group("provider", &[SettingRow::Note(Note::AiSent), Embedded(Pane::AiProvider)]), // P13: what is sent, where the provider is chosen
    group("credentials", &[Embedded(Pane::Credentials)]),
    group("requests", &[Field(F::Ai(Ai::RequestTimeout)), Field(F::Ai(Ai::MaxRetries))]),
    group("budget", &[Field(F::Ai(Ai::DailyRequestBudget)), Field(F::Ai(Ai::DailyTokenCap)), Field(F::Ai(Ai::AskBeforeSpending)), Field(F::Ai(Ai::QuietRequests)), Embedded(Pane::Usage)]), // P12: the usage meter
];
const EMBEDDINGS: &[SettingsGroup] = &[
    group("model", &[Field(F::Embeddings(Emb::Provider)), Field(F::Embeddings(Emb::Model)), Field(F::Embeddings(Emb::Endpoint)), Field(F::Embeddings(Emb::Dimensions))]),
    group("chunking", &[Field(F::Embeddings(Emb::ChunkSize)), Field(F::Embeddings(Emb::ChunkOverlap))]),
    group("index", &[Field(F::Embeddings(Emb::SemanticSearch)), Action(Cmd::ReindexEmbeddings), Action(Cmd::CancelReindex)]),
];
const IMAGES: &[SettingsGroup] = &[
    group("engine", &[Field(F::Images(Img::DefaultEngine)), Field(F::Images(Img::Size)), Field(F::Images(Img::StylePrefix))]),
];
const AGENTS: &[SettingsGroup] = &[
    group("autonomy", &[Field(F::Agents(Agt::AutonomousPosting)), Embedded(Pane::SchedulerStatus), Field(F::Agents(Agt::MaxConcurrent))]),
    group("limits", &[Field(F::Agents(Agt::PostsPerHour)), Field(F::Agents(Agt::ReplyDepthLimit))]), // P12: both wired now
    group("quiet", &[Field(F::Agents(Agt::QuietHours)), Field(F::Agents(Agt::QuietStart)), Field(F::Agents(Agt::QuietEnd))]),
    group("rules", &[Field(F::Agents(Agt::RulesPaused))]), // if-then posts
];
const SYMBOLS: &[SettingsGroup] = &[group("sets", &[Embedded(Pane::SymbolSets)])]; // S13
const LICENCES: &[SettingsGroup] = &[group("icons", &[Embedded(Pane::Licences)])];
const ABOUT: &[SettingsGroup] = &[group("app", &[Embedded(Pane::About)])];
const CODE: &[SettingsGroup] = &[
    group("runner", &[Field(F::Code(CodeField::Enabled)), Field(F::Code(CodeField::Timeout))]), // P4
    group("runtimes", &[Embedded(Pane::Runtimes)]), // P1
];
const LEARNING: &[SettingsGroup] = &[
    group("reviews", &[Field(F::Learning(Lrn::DailyReviewLimit)), Field(F::Learning(Lrn::NewCardsPerDay)), Field(F::Learning(Lrn::DesiredRetention))]),
    group("reminder", &[Field(F::Learning(Lrn::ReviewReminder)), Field(F::Learning(Lrn::ReminderHour))]),
    group("weekly", &[Field(F::Learning(Lrn::WeeklyReminder)), Field(F::Learning(Lrn::WeeklyDay)), Field(F::Learning(Lrn::WeeklyHour))]), // sb E2
    group("languages", &[Field(F::Learning(Lrn::StudyLanguage))]), // N20
];
const JOURNEY: &[SettingsGroup] = &[ // WS4
    group("journey", &[Field(F::Journey(Jny::Enabled)), Field(F::Journey(Jny::XpToasts)), Field(F::Journey(Jny::Celebrations)), Field(F::Journey(Jny::Class)), Field(F::Journey(Jny::DailyQuests))]),
    group("pomodoro", &[Field(F::Journey(Jny::WorkMinutes)), Field(F::Journey(Jny::ShortBreak)), Field(F::Journey(Jny::LongBreak)), Field(F::Journey(Jny::Rounds)), Field(F::Journey(Jny::AutoStart)), Field(F::Journey(Jny::Sound)), Field(F::Journey(Jny::PeriodNotices))]),
    group("cadence", &[Field(F::Journey(Jny::CadenceView)), Field(F::Journey(Jny::CountReviews)), Field(F::Journey(Jny::CountFocus))]),
    group("danger", &[Action(Cmd::ResetJourney)]),
];
const IMPORT: &[SettingsGroup] = &[
    group("splitting", &[Field(F::Import(Imp::Segmentation))]), // who imports post as: General › Identity (U-60)
    group("files", &[Field(F::Import(Imp::MaxFileMb)), Field(F::Import(Imp::KeepOriginal))]),
];
const PRIVACY: &[SettingsGroup] = &[
    group("storage", &[Path(DataFolder::Database), Path(DataFolder::Media)]),
    group("maintenance", &[Action(Cmd::Backup), Action(Cmd::Export), Action(Cmd::EncryptedSnapshot), Action(Cmd::RestoreSnapshot), Action(Cmd::ClearCaches)]), // sb F2: export, snapshots
    group("privacy", &[SettingRow::Note(Note::AiData), Field(F::Privacy(PrivacyField::LinkPreviews)), Field(F::Privacy(PrivacyField::JournalInSearch)), Field(F::Privacy(PrivacyField::Telemetry))]),
];
const NOTIFICATIONS: &[SettingsGroup] = &[group(
    "toasts",
    &[Field(F::Notifications(Ntf::Toasts)), Field(F::Notifications(Ntf::Confirmations)), Field(F::Notifications(Ntf::AiFailures)), Field(F::Notifications(Ntf::DueReminders)), Field(F::Notifications(Ntf::RuleRuns))],
)];
const SHORTCUTS: &[SettingsGroup] = &[group("keymap", &[Action(Cmd::OpenKeymap)])];
const ADVANCED: &[SettingsGroup] = &[
    group("diagnostics", &[Field(F::Advanced(Adv::DeveloperOptions))]),
    group("developer_api", &[ // WS1
        Field(F::Advanced(Adv::DevApi)), Embedded(Pane::DevApiStatus), Field(F::Advanced(Adv::DevApiHttpPort)), Field(F::Advanced(Adv::DevApiTcpPort)),
        Action(Cmd::CopyDevApiToken), Action(Cmd::RegenerateDevApiToken), Action(Cmd::OpenDevApiExplorer),
    ]),
    group("reset", &[Action(Cmd::ResetAll)]),
];

/// The grouped cards of `tab`, in display order.
pub fn groups(tab: SettingsTab) -> &'static [SettingsGroup] {
    match tab {
        SettingsTab::General => GENERAL,
        SettingsTab::Appearance => APPEARANCE,
        SettingsTab::ReadingWriting => WRITING,
        SettingsTab::AiIntelligence => AI,
        SettingsTab::Embeddings => EMBEDDINGS,
        SettingsTab::Images => IMAGES,
        SettingsTab::Agents => AGENTS,
        SettingsTab::Learning => LEARNING,
        SettingsTab::Journey => JOURNEY,
        SettingsTab::Import => IMPORT,
        SettingsTab::PrivacyData => PRIVACY,
        SettingsTab::Notifications => NOTIFICATIONS,
        SettingsTab::Shortcuts => SHORTCUTS,
        SettingsTab::Symbols => SYMBOLS,
        SettingsTab::Licences => LICENCES,
        SettingsTab::Code => CODE,
        SettingsTab::Advanced => ADVANCED,
        SettingsTab::About => ABOUT,
    }
}

/// Every `(category, row)` pair, in window order.
pub fn all_rows() -> Vec<(SettingsTab, SettingRow)> {
    SettingsTab::ALL
        .into_iter()
        .flat_map(|tab| groups(tab).iter().flat_map(move |group| group.rows.iter().map(move |row| (tab, *row))))
        .collect()
}
