//! A post's version entries (immutable posts): Edit & history › Versions › (Timeline, Compare
//! with › each version, Changelog), "Lock this post" on the user's own post, and "Ask author to
//! revise ›" with what to rethink on an agent's post.

use super::events::DataEvent;
use super::post_menu::{item, DataControls};
use crate::domain::data::history::{RevisionId, SemVer};
use crate::domain::PostId;
use crate::ui::features::composer::version_label;
use crate::ui::icons::LucideIcon;
use crate::ui::menus::{post_ids as ids, MenuItem, MenuSection, MenuSpec, MenuText, Submenu};
use rust_i18n::t;

/// Most versions "Compare with" lists (the newest).
const COMPARE_LIMIT: usize = 8;

/// What the card knows of a post's versions.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PostVersions {
    /// The version shown.
    pub current: SemVer,
    /// Every other version, newest first.
    pub earlier: Vec<(RevisionId, SemVer)>,
    /// The newest changelog lines (`v1.2.0 · Minor · note`), for the card's badge.
    pub changelog: Vec<String>,
}

/// What an agent is asked to rethink.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReviseFocus {
    /// Rethink the claim itself.
    Rethink,
    /// Say it more tightly.
    Tighten,
    /// Bring in what was said since (the replies).
    Answer,
}

impl ReviseFocus {
    pub const ALL: [Self; 3] = [Self::Rethink, Self::Tighten, Self::Answer];

    /// Stable key (locale keys `versions.revise.<key>`, menu ids).
    pub const fn key(self) -> &'static str {
        match self {
            Self::Rethink => "rethink",
            Self::Tighten => "tighten",
            Self::Answer => "answer",
        }
    }
}

/// One interaction with a post's version entries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VersionsMenuEvent {
    /// The post's timeline in the Versions place.
    Timeline(PostId),
    /// The timeline comparing this version with the one shown.
    Compare(PostId, RevisionId),
    /// Locks the post (`true`) or unlocks it.
    Lock(PostId, bool),
    /// Asks the post's agent for a revised version.
    Revise(PostId, ReviseFocus),
}

/// Versions › Timeline, Compare with ›, Changelog; once the post has another version.
pub(super) fn versions_submenu(controls: &DataControls) -> Option<Submenu> {
    if controls.revisions == 0 {
        return None;
    }
    let earlier = controls.versions.as_ref().map(|versions| versions.earlier.as_slice()).unwrap_or_default();
    let (post, on_event) = (&controls.post_id, &controls.on_event);
    let timeline = item(ids::VERSION_TIMELINE, MenuText::key("versions.menu.timeline"), LucideIcon::GitBranch, DataEvent::Versions(VersionsMenuEvent::Timeline(post.clone())), on_event);
    let compare = earlier.iter().take(COMPARE_LIMIT).map(|(id, number)| item(ids::VERSION_COMPARE_WITH, MenuText::plain(version_label(*number)), LucideIcon::GitCompareArrows, DataEvent::Versions(VersionsMenuEvent::Compare(post.clone(), id.clone())), on_event));
    let compare = (!earlier.is_empty()).then(|| Submenu::new(ids::VERSION_COMPARE, MenuText::key("versions.menu.compare"), MenuSpec::new().section(MenuSection::new().entries(compare))).icon(LucideIcon::GitCompareArrows));
    let label = MenuText::keyed("versions.menu.changelog", t!("versions.menu.changelog", count = controls.revisions).to_string());
    let changelog = item(ids::HISTORY, label, LucideIcon::RotateCcwClock, DataEvent::OpenPostHistory(post.clone()), on_event);
    let spec = MenuSpec::new().section(MenuSection::new().entry(timeline).entry_opt(compare).entry(changelog));
    Some(Submenu::new(ids::VERSIONS, MenuText::key("versions.menu.versions"), spec).icon(LucideIcon::RotateCcwClock))
}

/// "Lock this post" (ticked while locked) on the user's own post; locked by the setting, it
/// stays ticked and only says so.
pub(super) fn lock_item(controls: &DataControls) -> Option<MenuItem> {
    let locked = controls.immutable || controls.immutable_by_setting;
    let lock = !controls.immutable;
    let entry = item(ids::LOCK_POST, MenuText::key("versions.menu.lock"), LucideIcon::Lock, DataEvent::Versions(VersionsMenuEvent::Lock(controls.post_id.clone(), lock)), &controls.on_event).checked(locked);
    let entry = if controls.immutable_by_setting { entry.disabled_because(MenuText::key("versions.menu.lock_by_setting")) } else { entry };
    (controls.own && !controls.locked).then_some(entry)
}

/// "Ask author to revise ›" on an agent's post: rethink it, tighten it, or answer its replies.
pub(super) fn revise_submenu(controls: &DataControls) -> Option<Submenu> {
    if controls.own || controls.locked || !controls.by_agent {
        return None;
    }
    let focus = ReviseFocus::ALL.map(|focus| {
        let id = format!("{}{}", ids::REVISE_PREFIX, focus.key());
        item(id, MenuText::key(format!("versions.revise.{}", focus.key())), LucideIcon::Sparkles, DataEvent::Versions(VersionsMenuEvent::Revise(controls.post_id.clone(), focus)), &controls.on_event)
    });
    Some(Submenu::new(ids::ASK_REVISE, MenuText::key("versions.menu.ask_revise"), MenuSpec::new().section(MenuSection::new().entries(focus))).icon(LucideIcon::Sparkles))
}

/// What every card's version entries and badge share (immutable posts).
#[derive(Debug, Clone, Default)]
pub struct VersionFacts {
    /// The versions of each versioned post, by post id.
    pub posts: std::collections::HashMap<String, std::rc::Rc<PostVersions>>,
    /// The posts locked by their author, by id.
    pub locked: std::collections::HashSet<String>,
    /// Every post is immutable (Settings › Writing).
    pub by_setting: bool,
}
