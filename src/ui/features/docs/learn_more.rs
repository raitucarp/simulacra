//! "Learn more": a quiet link (or menu item) that opens the page about what it stands beside,
//! and which topic each place, Settings category and Settings row is about.

use super::actions::OpenDocsPage;
use crate::docs::LearnTopic;
use crate::domain::preferences::{AgentField, AiField, EmbeddingField, GeneralField, LearningField, PrivacyField, SettingField, WritingField};
use crate::theme::ThemeTokens;
use crate::ui::components::observed;
use crate::ui::dev_ids;
use crate::ui::features::command_palette::CommandId;
use crate::ui::features::forge::widgets::KeyboardStop;
use crate::ui::features::settings::{SettingRow, SettingsCommand, SettingsTab};
use crate::ui::icons::LucideIcon;
use crate::ui::menus::{MenuItem, MenuText};
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;
use std::rc::Rc;

use LearnTopic as T;

/// Id of the menu item.
const ITEM_ID: &str = "docs.learn_more";
const LABEL_KEY: &str = "docs.learn_more";

fn open(topic: LearnTopic, window: &mut Window, cx: &mut App) {
    window.dispatch_action(Box::new(OpenDocsPage(topic)), cx);
}

/// The link, as small and quiet as the hint it stands beside.
pub fn learn_more(topic: LearnTopic, theme: &ThemeTokens) -> impl IntoElement {
    let hover = theme.text_primary;
    let link = div()
        .id(dev_ids::item(dev_ids::LEARN_MORE, &topic.key()))
        .role(Role::Link)
        .flex()
        .flex_none()
        .items_center()
        .gap(theme.inline_gap)
        .rounded(theme.radius_xs)
        .cursor_pointer()
        .text_size(theme.font_size_hint)
        .text_color(theme.link_text)
        .hover(move |style| style.text_color(hover))
        .keyboard_stop(theme, Rc::new(move |window, cx| open(topic, window, cx)))
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            open(topic, window, cx);
        })
        .child(Icon::new(LucideIcon::BookOpen).size(theme.icon_size_sm))
        .child(t!(LABEL_KEY).to_string());
    observed(link)
}

/// The menu item opening the page about `topic`.
pub fn learn_item(topic: LearnTopic) -> MenuItem {
    MenuItem::new(ITEM_ID, MenuText::key(LABEL_KEY)).icon(LucideIcon::BookOpen).action(Box::new(OpenDocsPage(topic))).on_click(move |window, cx| open(topic, window, cx))
}

/// What the place `open` opens is about.
pub const fn topic_of_place(open: CommandId) -> Option<LearnTopic> {
    Some(match open {
        CommandId::GoTimeline => T::Timeline,
        CommandId::GoKnowledge => T::Vault,
        CommandId::GoAgents | CommandId::GoPersonas => T::Agents,
        CommandId::GoMindGraph => T::MindGraph,
        CommandId::GoReview => T::Review,
        CommandId::GoInsights => T::Insights,
        CommandId::GoJournal => T::Journal,
        CommandId::GoJourney => T::Journey,
        CommandId::GoArena => T::Arena,
        CommandId::GoTasks => T::Tasks,
        CommandId::GoRules => T::SettingsAgents, // the Rules guide replaces this with its docs
        CommandId::GoVersions => T::SettingsWriting, // immutable posts: their settings, until the Versions docs
        CommandId::GoCanvas => T::MindGraph, // the nearest page until the Canvas has its own docs
        CommandId::GoFrames => T::MindGraph, // the nearest page until Frames have their own docs
        CommandId::GoAlchemy => T::MindGraph, // alchemy: its own page comes with the docs stage
        CommandId::GoSearch => T::Search,
        CommandId::GoPublications => T::Saved, // publications are arranged from collections; their own docs replace this
        CommandId::GoTextStudio => T::Timeline, // shaping a post's text; its own docs replace this
        _ => return None,
    })
}

/// The page about a category of Settings.
pub const fn topic_of_tab(tab: SettingsTab) -> LearnTopic {
    match tab {
        SettingsTab::General => T::SettingsGeneral,
        SettingsTab::Appearance => T::SettingsAppearance,
        SettingsTab::ReadingWriting => T::SettingsWriting,
        SettingsTab::AiIntelligence => T::SettingsAi,
        SettingsTab::Embeddings => T::SettingsEmbeddings,
        SettingsTab::Images => T::SettingsImages,
        SettingsTab::Agents => T::SettingsAgents,
        SettingsTab::Learning => T::SettingsLearning,
        SettingsTab::Journey => T::SettingsJourney,
        SettingsTab::Import => T::SettingsImport,
        SettingsTab::PrivacyData => T::SettingsPrivacy,
        SettingsTab::Notifications => T::SettingsNotifications,
        SettingsTab::Shortcuts | SettingsTab::Advanced => T::SettingsShortcuts,
        SettingsTab::Code => T::SettingsCode,
        SettingsTab::Symbols => T::SettingsSymbols,
        SettingsTab::Licences => T::SettingsIconSets,
    }
}

/// The page about one setting, where it has more to say than its category's.
pub const fn topic_of_row(row: SettingRow) -> Option<LearnTopic> {
    Some(match row {
        SettingRow::Field(SettingField::General(GeneralField::Language)) => T::Language,
        SettingRow::Field(SettingField::Writing(WritingField::AtomicHints)) => T::AtomicNotes,
        SettingRow::Field(SettingField::Writing(WritingField::ReadabilityMeter)) => T::Readability,
        SettingRow::Field(SettingField::Writing(WritingField::FeedBudget)) => T::FeedBudget,
        SettingRow::Field(SettingField::Ai(AiField::AskBeforeSpending)) => T::Spending,
        SettingRow::Field(SettingField::Embeddings(EmbeddingField::SemanticSearch)) => T::MeaningSearch,
        SettingRow::Field(SettingField::Agents(AgentField::AutonomousPosting)) => T::AutonomousLoop,
        SettingRow::Field(SettingField::Learning(LearningField::DesiredRetention)) => T::SpacedRepetition,
        SettingRow::Field(SettingField::Privacy(PrivacyField::JournalInSearch)) => T::JournalPrivacy,
        SettingRow::Action(SettingsCommand::Backup) => T::Backups,
        SettingRow::Action(SettingsCommand::Export) => T::Export,
        SettingRow::Action(SettingsCommand::EncryptedSnapshot) => T::Snapshots,
        SettingRow::Action(SettingsCommand::OpenKeymap) => T::Keyboard,
        _ => return None,
    })
}
