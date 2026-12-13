//! The places visited this session, with Back and Forward (U-45). A place is a screen in a
//! workspace and what is open on it; its details (how far a list was scrolled, the docs page)
//! follow the screen while it shows, so Back returns to it as it was left.

use crate::domain::PostId;
use crate::state::NavigationTab;
use gpui_kit::ListOffset;

/// Most places kept; the oldest goes first.
pub const MAX_VISITS: usize = 50;

/// What is open on a screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Focus {
    None,
    /// A thread in the Timeline's inspector.
    Thread(PostId),
    /// A document's entry in the Knowledge Vault.
    Document(String),
    /// A research canvas.
    Canvas(PostId),
}

/// A screen, the workspace it showed in and what was open on it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    pub tab: NavigationTab,
    pub workspace: String,
    pub focus: Focus,
}

/// How a place was left: the stream's scroll and the docs page.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Details {
    pub stream: Option<ListOffset>,
    pub docs_page: Option<String>,
}

/// One place in the history.
#[derive(Debug, Clone, PartialEq)]
pub struct Visit {
    pub place: Place,
    pub details: Details,
    /// Opened from a result of the Search page (it offers "← Results").
    pub from_search: bool,
}

/// How a place that differs from the current one comes in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arrival {
    /// A new visit (forgetting what was ahead).
    Visit,
    /// A new visit from a search result.
    FromSearch,
    /// Takes the current visit's spot: a step through the posts, or a restored place.
    Quiet,
}

/// The visits of this session and where the user is among them.
#[derive(Debug, Clone, Default)]
pub struct PlaceHistory {
    visits: Vec<Visit>,
    at: usize,
}

impl PlaceHistory {
    /// The place being shown.
    pub fn current(&self) -> Option<&Visit> {
        self.visits.get(self.at)
    }

    pub fn can_go_back(&self) -> bool {
        self.at > 0
    }

    pub fn can_go_forward(&self) -> bool {
        self.at + 1 < self.visits.len()
    }

    /// How many places are kept.
    pub fn len(&self) -> usize {
        self.visits.len()
    }

    pub fn is_empty(&self) -> bool {
        self.visits.is_empty()
    }

    /// Notes `place` on screen: the same place keeps its visit with fresh `details`; closing
    /// what was open, or a quiet arrival, changes the visit in place; anything else is a visit.
    pub fn observe(&mut self, place: Place, details: Details, arrival: Arrival) {
        match self.visits.get_mut(self.at) {
            Some(visit) if visit.place == place => visit.details = details,
            Some(visit) if arrival == Arrival::Quiet || closes(&visit.place, &place) => {
                (visit.place, visit.details) = (place, details);
            }
            _ => self.push(Visit { place, details, from_search: arrival == Arrival::FromSearch }),
        }
    }

    fn push(&mut self, visit: Visit) {
        self.visits.truncate(self.at + 1);
        self.visits.push(visit);
        if self.visits.len() > MAX_VISITS {
            self.visits.remove(0);
        }
        self.at = self.visits.len() - 1;
    }

    /// Steps back; the place it leads to.
    pub fn back(&mut self) -> Option<Visit> {
        self.at = self.at.checked_sub(1)?;
        self.current().cloned()
    }

    /// Steps forward; the place it leads to.
    pub fn forward(&mut self) -> Option<Visit> {
        if !self.can_go_forward() {
            return None;
        }
        self.at += 1;
        self.current().cloned()
    }

    /// Forgets every place (another network: its posts are not this one's).
    pub fn clear(&mut self) {
        (self.visits, self.at) = (Vec::new(), 0);
    }

    /// Whether the place shown was opened from the Search page, which is one step back.
    pub fn came_from_search(&self) -> bool {
        let before = self.at.checked_sub(1).and_then(|at| self.visits.get(at));
        self.current().is_some_and(|visit| visit.from_search) && before.is_some_and(|visit| visit.place.tab == NavigationTab::Search)
    }
}

/// Whether going from `before` to `after` only closed what was open on the same screen.
fn closes(before: &Place, after: &Place) -> bool {
    before.tab == after.tab && before.workspace == after.workspace && after.focus == Focus::None
}
