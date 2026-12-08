//! The Versions place (immutable posts): how the user's and the agents' thoughts changed. The
//! Stream tab lists every version across posts, grouped by day and filtered by author, bump and
//! date, each with an inline collapsible word diff; the Timeline tab shows one post's version
//! tree beside the comparison of two versions (inline or side by side), its changelog, and
//! "Restore as a new version".

mod diff;
mod entry;
mod filters;
mod header;
mod stream;
#[cfg(test)]
mod tests;
mod timeline;

pub use diff::{render_side_by_side, DiffMode};
pub use timeline::TimelineView;

use crate::domain::data::history::stream::{DateWindow, DayGroup, StreamFilter, WhoFilter};
use crate::domain::data::history::Bump;
use crate::domain::PostId;
use crate::theme::ThemeTokens;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use gpui_kit::*;
use std::collections::HashSet;
use std::rc::Rc;

/// The two tabs of the place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VersionsTab {
    #[default]
    Stream,
    Timeline,
}

impl VersionsTab {
    pub const ALL: [Self; 2] = [Self::Stream, Self::Timeline];

    /// Stable key (locale keys `versions.tab.<key>`, dev ids).
    pub const fn key(self) -> &'static str {
        match self {
            Self::Stream => "stream",
            Self::Timeline => "timeline",
        }
    }
}

/// Everything the Versions place asks the shell to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VersionsEvent {
    Tab(VersionsTab),
    Who(WhoFilter),
    Bump(Option<Bump>),
    Window(DateWindow),
    /// Opens or folds the diff of the stream entry with this key.
    ToggleDiff(String),
    DiffMode(DiffMode),
    /// The post's timeline.
    OpenTimeline(PostId),
    /// The timeline's comparison: version A, version B.
    Pick(usize),
    Compare(usize),
    /// Brings version A back as a new version.
    Restore,
    /// Asks an agent to write the missing note of the version the post shows.
    DraftNote(PostId),
    OpenPost(PostId),
}

pub type VersionsAction = Rc<dyn Fn(VersionsEvent, &mut Window, &mut App) + 'static>;

/// A click that sends `event`.
pub(crate) fn send(on_event: &VersionsAction, event: VersionsEvent) -> impl Fn(&mut Window, &mut App) + 'static {
    let on_event = on_event.clone();
    move |window, cx| on_event(event.clone(), window, cx)
}

/// An agent the filters offer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentChoice {
    pub id: crate::domain::ProfileId,
    pub name: String,
}

/// What the place shows.
pub struct VersionsView<'a> {
    pub tab: VersionsTab,
    pub filter: &'a StreamFilter,
    pub agents: Vec<AgentChoice>,
    /// Every author's name, by profile id.
    pub names: &'a std::collections::HashMap<String, String>,
    /// The stream after the filters, by day, and how many events there are in all.
    pub days: Vec<DayGroup>,
    pub total: usize,
    pub expanded: &'a HashSet<String>,
    pub diff_mode: DiffMode,
    pub timeline: Option<TimelineView<'a>>,
    pub on_event: VersionsAction,
}

/// The place: its header and tabs, then the tab shown.
pub fn render_versions_page(view: VersionsView<'_>, theme: &ThemeTokens) -> AnyElement {
    let body = match view.tab {
        VersionsTab::Stream => stream::render_stream(&view, theme),
        VersionsTab::Timeline => timeline::render_timeline(&view, theme),
    };
    let column = div().w_full().max_w(theme.tasks_page_max_width).flex().flex_col().gap(theme.section_gap).child(header::header(&view, theme)).child(body);
    div().dev_id(dev_ids::VERSIONS).size_full().overflow_y_scroll().bg(theme.bg_app).flex().justify_center().items_start().px(theme.panel_padding).py(theme.panel_padding).child(column).into_any_element()
}
