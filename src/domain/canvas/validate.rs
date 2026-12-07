//! Which connections can be drawn, and keeping a canvas consistent after cards or groups go.

use super::link::{Connection, Direction, LinkKind};
use super::spec::CanvasSpec;

/// Longest label a connection can carry.
pub const MAX_LABEL_CHARS: usize = 60;

/// Why a connection cannot be drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkProblem {
    /// Both ends are the same card.
    SelfLoop,
    /// An end is not on this canvas.
    MissingEnd,
    /// The same two cards already have a connection of this type.
    Duplicate,
    /// A custom connection needs a name.
    Unnamed,
    LabelTooLong,
}

impl LinkProblem {
    /// Stable key (locale keys `canvas.problem.<key>`).
    pub const fn key(self) -> &'static str {
        match self {
            Self::SelfLoop => "self_loop",
            Self::MissingEnd => "missing_end",
            Self::Duplicate => "duplicate",
            Self::Unnamed => "unnamed",
            Self::LabelTooLong => "label_too_long",
        }
    }
}

/// Whether `a` and `b` join the same cards the same way (`b` reversed counts when either
/// is undirected or two-way).
fn same_ends(a: &Connection, b: &Connection) -> bool {
    let directed = a.direction == Direction::Forward && b.direction == Direction::Forward;
    if directed { a.from.post == b.from.post && a.to.post == b.to.post } else { a.pair() == b.pair() }
}

impl CanvasSpec {
    /// Whether `link` can be drawn (an existing connection with its id is ignored, so an
    /// edit is checked against the others).
    pub fn check_link(&self, link: &Connection) -> Result<(), LinkProblem> {
        if link.from.post == link.to.post {
            return Err(LinkProblem::SelfLoop);
        }
        if !self.holds(&link.from.post) || !self.holds(&link.to.post) {
            return Err(LinkProblem::MissingEnd);
        }
        let label = link.label.trim();
        if link.kind == LinkKind::Custom && label.is_empty() {
            return Err(LinkProblem::Unnamed);
        }
        if label.chars().count() > MAX_LABEL_CHARS {
            return Err(LinkProblem::LabelTooLong);
        }
        let taken = self.links.iter().any(|other| other.id != link.id && other.kind == link.kind && same_ends(other, link) && (link.kind != LinkKind::Custom || other.label.trim() == label));
        if taken {
            return Err(LinkProblem::Duplicate);
        }
        Ok(())
    }

    /// Adds `link` under a fresh id, returning the id.
    pub fn connect(&mut self, mut link: Connection) -> Result<u32, LinkProblem> {
        link.id = self.next_id();
        link.label = link.label.trim().to_string();
        self.check_link(&link)?;
        let id = link.id;
        self.links.push(link);
        Ok(id)
    }

    /// Replaces the connection with `link`'s id.
    pub fn update_link(&mut self, link: Connection) -> Result<(), LinkProblem> {
        self.check_link(&link)?;
        match self.links.iter_mut().find(|other| other.id == link.id) {
            Some(slot) => *slot = link,
            None => return Err(LinkProblem::MissingEnd),
        }
        Ok(())
    }

    pub fn link(&self, id: u32) -> Option<&Connection> {
        self.links.iter().find(|link| link.id == id)
    }

    pub fn remove_link(&mut self, id: u32) -> bool {
        let before = self.links.len();
        self.links.retain(|link| link.id != id);
        before != self.links.len()
    }

    /// Drops what no longer fits: repeated cards, connections whose ends left or that are
    /// no longer valid, and group parents that are missing or would loop.
    pub fn tidied(mut self) -> Self {
        let mut seen = std::collections::HashSet::new();
        self.items.retain(|item| seen.insert(item.post.clone()));
        let links = std::mem::take(&mut self.links);
        for link in links {
            if self.check_link(&link).is_ok() {
                self.links.push(link);
            }
        }
        let ids: Vec<u32> = self.groups.iter().map(|group| group.id).collect();
        for index in 0..self.groups.len() {
            let parent = self.groups[index].parent;
            if parent.is_some_and(|p| !ids.contains(&p) || self.would_loop(self.groups[index].id, p)) {
                self.groups[index].parent = None;
            }
        }
        self
    }

    /// Whether making `parent` the parent of `child` closes a loop.
    pub fn would_loop(&self, child: u32, parent: u32) -> bool {
        let mut at = Some(parent);
        for _ in 0..=self.groups.len() {
            match at {
                Some(id) if id == child => return true,
                Some(id) => at = self.group(id).and_then(|group| group.parent),
                None => return false,
            }
        }
        true
    }
}
