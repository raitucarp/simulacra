//! The menus of the Arrange screen: Publish ▸ (a file, a folder, online, a release again),
//! an entry's role and its pinned version. All short and nested.

use super::{send, ChainEvent, ChainRow, PublishAction, PublishEvent, ReleaseRow};
use crate::domain::publish::{EntryRole, FormatKey, TargetKind};
use crate::ui::icons::LucideIcon;
use crate::ui::menus::{MenuItem, MenuSection, MenuSpec, MenuText, Submenu};

/// Most releases Publish ▸ Again lists.
const RECENT_RELEASES: usize = 5;
const FILES: [FormatKey; 8] = [FormatKey::Print, FormatKey::Pdf, FormatKey::Epub, FormatKey::Html, FormatKey::Markdown, FormatKey::Json, FormatKey::Csv, FormatKey::Text];
const FOLDERS: [FormatKey; 2] = [FormatKey::Site, FormatKey::MarkdownFolder];

/// The icon of a format.
pub fn format_icon(format: FormatKey) -> LucideIcon {
    match format {
        FormatKey::Print => LucideIcon::FileText,
        FormatKey::Pdf => LucideIcon::BookOpenText,
        FormatKey::Epub => LucideIcon::BookMarked,
        FormatKey::Html => LucideIcon::AppWindow,
        FormatKey::Site => LucideIcon::Globe,
        FormatKey::Markdown => LucideIcon::Hash,
        FormatKey::MarkdownFolder => LucideIcon::FolderTree,
        FormatKey::Json => LucideIcon::Database,
        FormatKey::Csv => LucideIcon::LayoutGrid,
        FormatKey::Text => LucideIcon::Type,
    }
}

fn format_item(id: &str, format: FormatKey, target: TargetKind, on_event: &PublishAction) -> MenuItem {
    let label = MenuText::key(format!("publish.format.{}", format.key()));
    MenuItem::new(format!("{id}.{}", format.key()), label).icon(format_icon(format)).on_click(send(on_event, PublishEvent::Publish(format, target)))
}

fn again(releases: &[ReleaseRow], on_event: &PublishAction) -> Option<Submenu> {
    let items: Vec<MenuItem> = releases.iter().rev().take(RECENT_RELEASES).map(|release| {
        let label = format!("{} · {} · {}", release.version, crate::ui::features::data::tr(&format!("publish.format.{}", release.format.key())), release.when);
        MenuItem::new(format!("publish.again.{}", release.index), MenuText::plain(label)).icon(format_icon(release.format)).on_click(send(on_event, PublishEvent::Republish(release.index)))
    }).collect();
    (!items.is_empty()).then(|| Submenu::new("publish.again", MenuText::key("publish.menu.again"), MenuSpec::of(items)).icon(LucideIcon::RotateCcwClock))
}

/// Publish ▸: Save a file ▸, Save a folder ▸, Online ▸ (a git repository ▸, GitHub Pages) and
/// Publish again ▸ once there are releases.
pub fn publish_menu(on_event: &PublishAction, releases: &[ReleaseRow]) -> MenuSpec {
    let files = Submenu::new("publish.file", MenuText::key("publish.menu.file"), MenuSpec::of(FILES.map(|f| format_item("publish.file", f, TargetKind::Folder, on_event)))).icon(LucideIcon::Download);
    let folders = Submenu::new("publish.folder", MenuText::key("publish.menu.folder"), MenuSpec::of(FOLDERS.map(|f| format_item("publish.folder", f, TargetKind::Folder, on_event)))).icon(LucideIcon::Folder);
    let git = Submenu::new("publish.git", MenuText::key("publish.menu.git"), MenuSpec::of(FOLDERS.map(|f| format_item("publish.git", f, TargetKind::Git, on_event)))).icon(LucideIcon::GitBranch);
    let pages = MenuItem::new("publish.pages", MenuText::key("publish.menu.pages")).icon(LucideIcon::Globe).on_click(send(on_event, PublishEvent::Publish(FormatKey::Site, TargetKind::GitHubPages)));
    let online = Submenu::new("publish.online", MenuText::key("publish.menu.online"), MenuSpec::new().section(MenuSection::new().entry(git).entry(pages))).icon(LucideIcon::Rocket);
    MenuSpec::new().section(MenuSection::new().entry(files).entry(folders).entry(online)).section(MenuSection::new().entry_opt(again(releases, on_event)))
}

fn role_icon(role: EntryRole) -> LucideIcon {
    match role {
        EntryRole::Part => LucideIcon::Layers,
        EntryRole::Chapter => LucideIcon::BookOpen,
        EntryRole::Section => LucideIcon::Pilcrow,
        EntryRole::Interlude => LucideIcon::Feather,
        EntryRole::Epigraph => LucideIcon::Quote,
        EntryRole::FrontMatter => LucideIcon::ArrowUp,
        EntryRole::BackMatter => LucideIcon::ArrowDown,
    }
}

/// The roles an entry can take: the outline's, then the others.
pub(super) fn role_menu(row: &ChainRow, on_event: &PublishAction) -> MenuSpec {
    let item = |role: &EntryRole| {
        let label = MenuText::key(format!("publish.role.{}", role.key()));
        MenuItem::new(format!("publish.role.{}", role.key()), label).icon(role_icon(*role)).checked(row.role == *role).on_click(send(on_event, PublishEvent::Chain(ChainEvent::Role(row.index, *role))))
    };
    let (outline, others): (Vec<&EntryRole>, Vec<&EntryRole>) = EntryRole::ALL.iter().partition(|role| role.is_heading());
    MenuSpec::new().section(MenuSection::new().entries(outline.into_iter().map(item))).section(MenuSection::new().entries(others.into_iter().map(item)))
}

/// Follow the version the post shows, or pin one of its kept versions (newest first).
pub(super) fn pin_menu(row: &ChainRow, on_event: &PublishAction) -> MenuSpec {
    let follow = MenuItem::new("publish.pin.follow", MenuText::key("publish.chain.follow")).icon(LucideIcon::PinOff).checked(row.pinned.is_none()).on_click(send(on_event, PublishEvent::Chain(ChainEvent::Pin(row.index, None))));
    let versions = row.versions.iter().rev().take(8).map(|version| {
        MenuItem::new(format!("publish.pin.{version}"), MenuText::plain(format!("v{version}"))).icon(LucideIcon::Pin).checked(row.pinned == Some(*version)).on_click(send(on_event, PublishEvent::Chain(ChainEvent::Pin(row.index, Some(*version)))))
    });
    MenuSpec::new().section(MenuSection::new().entry(follow)).section(MenuSection::labelled("publish.chain.pin_to").entries(versions))
}
