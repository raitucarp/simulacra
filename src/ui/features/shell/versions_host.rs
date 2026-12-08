//! The Versions place in the shell (immutable posts): the stream of every version (cached until
//! a post changes), the post picked for its timeline, the filters, and what every card's
//! version entries and badge share.

use super::binder::Binder;
use super::view::AppView;
use crate::domain::data::history::stream::{day_groups, StreamFilter, VersionEvent};
use crate::domain::data::history::{version_list, RevisionSubject};
use crate::domain::{PostId, ProfileId};
use crate::state::semantic::hits::shortened;
use crate::state::store::read_only_history;
use crate::ui::features::composer::{bump_label_key, version_label};
use crate::ui::features::data::{tr, HistorySheet, PostVersions, ReviseFocus, VersionFacts};
use crate::ui::features::versions::{render_versions_page, AgentChoice, DiffMode, TimelineView, VersionsTab, VersionsView};
use gpui_kit::*;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// Characters of a post shown as the timeline's title.
const TITLE_CHARS: usize = 80;
/// Changelog lines a card's badge shows.
const BADGE_LINES: usize = 3;

/// What an agent was asked to do with a version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VersionAsk {
    /// Revise its own post.
    Revise { post: PostId, focus: ReviseFocus },
    /// Write the note of the version the post shows.
    Note { post: PostId },
}

/// What the Versions place keeps for the session.
#[derive(Default)]
pub struct VersionsHost {
    pub tab: VersionsTab,
    pub filter: StreamFilter,
    pub expanded: HashSet<String>,
    pub diff_mode: DiffMode,
    /// The post whose timeline shows.
    pub timeline: Option<HistorySheet>,
    /// Bumped when a version changes without the post index noticing (a drafted note).
    pub epoch: u64,
    /// The stream, by the post index revision and epoch it was read at.
    cache: RefCell<Option<((u64, u64), Rc<Vec<VersionEvent>>)>>,
    /// What each agent was asked, while its generation runs.
    pub asks: HashMap<ProfileId, VersionAsk>,
    /// When each agent last revised a post on its own this session.
    pub revised_at: HashMap<ProfileId, jiff::Timestamp>,
}

fn changelog_line(event: &VersionEvent) -> String {
    let note = if event.note.is_empty() { tr("versions.no_note") } else { event.note.clone() };
    format!("{} \u{b7} {} \u{b7} {note}", version_label(event.to), tr(bump_label_key(event.bump)))
}

impl AppView {
    /// Every version event, read again only once a post changed.
    pub(super) fn version_events_cached(&self) -> Rc<Vec<VersionEvent>> {
        let key = (self.state.index.revision(), self.versions.epoch);
        if let Some((at, events)) = self.versions.cache.borrow().as_ref().filter(|(at, _)| *at == key) {
            let _ = at;
            return events.clone();
        }
        let events = Rc::new(self.state.version_events());
        *self.versions.cache.borrow_mut() = Some((key, events.clone()));
        events
    }

    /// What every card's version entries and badge share.
    pub(super) fn version_facts(&self) -> Rc<VersionFacts> {
        let mut posts: HashMap<String, PostVersions> = HashMap::new();
        for event in self.version_events_cached().iter() {
            let entry = posts.entry(event.post.as_str().to_string()).or_insert_with(|| PostVersions { current: event.to, ..PostVersions::default() });
            if event.current {
                entry.current = event.to;
            } else if let Some(id) = &event.version {
                entry.earlier.push((id.clone(), event.to));
            }
            if let (true, Some(id), Some(from)) = (event.first, &event.parent, event.from) {
                if !entry.earlier.iter().any(|(known, _)| known == id) {
                    entry.earlier.push((id.clone(), from));
                }
            }
            if entry.changelog.len() < BADGE_LINES {
                entry.changelog.push(changelog_line(event));
            }
        }
        let posts = posts.into_iter().map(|(id, mut versions)| {
            versions.earlier.sort_by_key(|(_, number)| std::cmp::Reverse(*number));
            (id, Rc::new(versions))
        });
        let locked = self.state.posts.iter().filter(|post| post.extras.immutable).map(|post| post.id.as_str().to_string()).collect();
        Rc::new(VersionFacts { posts: posts.collect(), locked, by_setting: self.state.immutable_everywhere() })
    }

    /// The timeline of the post `id`: its version tree and the comparison sheet.
    pub(super) fn timeline_sheet(&self, id: &PostId) -> Option<HistorySheet> {
        let post = self.state.versioned_posts().find(|post| &post.id == id)?;
        let (revisions, head) = (self.state.post_revisions(id), post.extras.head.clone());
        let versions = version_list("", &self.state.history_text(post), head.as_ref(), &revisions);
        Some(HistorySheet::new(RevisionSubject::Post(id.clone()), shortened(&post.content, TITLE_CHARS), versions))
    }

    fn version_names(&self) -> HashMap<String, String> {
        let archived = self.state.archived_authors.values();
        self.state.user_profiles.iter().chain(archived).map(|p| (p.id.as_str().to_string(), p.name.clone())).collect()
    }

    fn version_agents(&self) -> Vec<AgentChoice> {
        let network = &self.state.active_network_id;
        let agents = self.state.user_profiles.iter().filter(|p| p.is_agent() && p.network_id.as_ref().is_none_or(|n| n == network));
        agents.map(|p| AgentChoice { id: p.id.clone(), name: p.name.clone() }).collect()
    }

    fn timeline_view<'a>(&'a self, sheet: &'a HistorySheet, bind: &Binder) -> TimelineView<'a> {
        let RevisionSubject::Post(id) = &sheet.subject else { return TimelineView { sheet, on_data: Rc::new(|_, _, _| {}), own: false, can_draft: false } };
        let post = self.state.versioned_posts().find(|post| &post.id == id);
        let own = post.is_some_and(|post| self.state.author_of(post).is_human_persona() && !read_only_history(post));
        let can_draft = post.and_then(|post| post.extras.head.as_ref()).is_some_and(|head| head.note.is_empty() && head.parent.is_some()) && !self.version_agents().is_empty();
        TimelineView { sheet, on_data: Rc::new(bind.with(Self::on_timeline_data)), own, can_draft }
    }

    /// The Versions place as it stands.
    pub(super) fn versions_page(&self, bind: &Binder) -> AnyElement {
        let events = self.version_events_cached();
        let (now, tz) = (jiff::Timestamp::now(), jiff::tz::TimeZone::system());
        let names = self.version_names();
        let days = day_groups(self.versions.filter.apply(&events, now, &tz), &tz);
        let timeline = self.versions.timeline.as_ref().map(|sheet| self.timeline_view(sheet, bind));
        let host = &self.versions;
        let view = VersionsView { tab: host.tab, filter: &host.filter, agents: self.version_agents(), names: &names, days, total: events.len(), expanded: &host.expanded, diff_mode: host.diff_mode, timeline, on_event: Rc::new(bind.with(Self::on_versions_event)) };
        render_versions_page(view, &self.theme)
    }
}
