//! Arranging the chain. Every change keeps it well formed ([`normalize`]): the first entry at
//! the top, each entry at most one level under the entry above, never deeper than
//! [`MAX_DEPTH`]. Moving an entry moves the entries nested under it too.

use super::spec::{ChainEntry, EntryItem, EntryRole, PublicationSpec};
use crate::domain::data::history::SemVer;
use crate::domain::PostId;

/// Deepest nesting: part › chapter › section.
pub const MAX_DEPTH: u8 = 2;

/// Clamps every depth so the chain nests well.
pub fn normalize(entries: &mut [ChainEntry]) {
    let mut above: Option<u8> = None;
    for entry in entries.iter_mut() {
        let most = above.map_or(0, |depth| (depth + 1).min(MAX_DEPTH));
        entry.depth = entry.depth.min(most);
        above = Some(entry.depth);
    }
}

/// The span `index..end` of an entry and the entries nested under it.
pub fn subtree(entries: &[ChainEntry], index: usize) -> std::ops::Range<usize> {
    let Some(head) = entries.get(index) else { return index..index };
    let end = entries[index + 1..].iter().position(|entry| entry.depth <= head.depth).map_or(entries.len(), |n| index + 1 + n);
    index..end
}

impl PublicationSpec {
    /// Adds `id` at the end (top level, a chapter); `false` when it is already in the chain.
    pub fn add_post(&mut self, id: PostId) -> bool {
        if self.contains(&id) {
            return false;
        }
        self.entries.push(ChainEntry::post(id));
        true
    }

    /// Adds every post of `ids` not in the chain yet, as one block in their order; how many
    /// were added.
    pub fn add_posts(&mut self, ids: impl IntoIterator<Item = PostId>) -> usize {
        ids.into_iter().map(|id| self.add_post(id)).filter(|added| *added).count()
    }

    /// Puts `entry` at `index` (clamped to the end) and nests it like the entry above.
    pub fn insert(&mut self, index: usize, mut entry: ChainEntry) {
        let index = index.min(self.entries.len());
        entry.depth = index.checked_sub(1).map_or(0, |above| self.entries[above].depth);
        self.entries.insert(index, entry);
        normalize(&mut self.entries);
    }

    /// Adds a separator after `index` (at the end when `None`).
    pub fn add_separator(&mut self, after: Option<usize>) {
        let at = after.map_or(self.entries.len(), |i| i + 1);
        self.insert(at, ChainEntry { item: EntryItem::Separator, role: EntryRole::Interlude, depth: 0 });
    }

    /// Adds an interlude of `text` after `index` (at the end when `None`).
    pub fn add_interlude(&mut self, after: Option<usize>, text: &str) {
        let at = after.map_or(self.entries.len(), |i| i + 1);
        self.insert(at, ChainEntry { item: EntryItem::Note { text: text.trim().to_string() }, role: EntryRole::Interlude, depth: 0 });
    }

    /// Moves the entry at `from`, with the entries nested under it, so it starts at `to`
    /// (counted in the chain before the move). Moving into its own block does nothing.
    pub fn move_entry(&mut self, from: usize, to: usize) -> bool {
        let block = subtree(&self.entries, from);
        if block.is_empty() || (to >= block.start && to <= block.end) {
            return false;
        }
        let moved: Vec<ChainEntry> = self.entries.drain(block.clone()).collect();
        let at = if to > block.end { to - block.len() } else { to }.min(self.entries.len());
        self.entries.splice(at..at, moved);
        normalize(&mut self.entries);
        true
    }

    /// Nests the entry at `index` one level deeper (with what is nested under it).
    pub fn indent(&mut self, index: usize) -> bool {
        self.shift(index, true)
    }

    /// Lifts the entry at `index` one level up (with what is nested under it).
    pub fn outdent(&mut self, index: usize) -> bool {
        self.shift(index, false)
    }

    fn shift(&mut self, index: usize, deeper: bool) -> bool {
        let Some(entry) = self.entries.get(index) else { return false };
        let most = index.checked_sub(1).map_or(0, |above| (self.entries[above].depth + 1).min(MAX_DEPTH));
        let wanted = if deeper { entry.depth + 1 } else { entry.depth.saturating_sub(1) };
        if wanted == entry.depth || wanted > most {
            return false;
        }
        let block = subtree(&self.entries, index);
        for nested in &mut self.entries[block] {
            nested.depth = if deeper { nested.depth + 1 } else { nested.depth.saturating_sub(1) };
        }
        normalize(&mut self.entries);
        true
    }

    pub fn set_role(&mut self, index: usize, role: EntryRole) {
        if let Some(entry) = self.entries.get_mut(index) {
            entry.role = role;
        }
    }

    /// Pins the post at `index` to `version` (`None`: follow the version it shows).
    pub fn pin(&mut self, index: usize, pinned: Option<SemVer>) {
        if let Some(EntryItem::Post { version, .. }) = self.entries.get_mut(index).map(|entry| &mut entry.item) {
            *version = pinned;
        }
    }

    /// Takes the entry at `index` out; what was nested under it moves up a level.
    pub fn remove(&mut self, index: usize) -> Option<ChainEntry> {
        if index >= self.entries.len() {
            return None;
        }
        let block = subtree(&self.entries, index);
        for nested in &mut self.entries[block.start + 1..block.end] {
            nested.depth = nested.depth.saturating_sub(1);
        }
        let removed = self.entries.remove(index);
        normalize(&mut self.entries);
        Some(removed)
    }

    /// The outline number of each entry (`1`, `1.2`, `1.2.1`); separators and entries that
    /// are not headings get none.
    pub fn numbers(&self) -> Vec<Option<String>> {
        let mut counters = [0usize; MAX_DEPTH as usize + 1];
        self.entries.iter().map(|entry| {
            let heading = entry.role.is_heading() && !matches!(entry.item, EntryItem::Separator);
            heading.then(|| {
                let depth = entry.depth as usize;
                counters[depth] += 1;
                counters[depth + 1..].iter_mut().for_each(|c| *c = 0);
                counters[..=depth].iter().map(|n| n.max(&1).to_string()).collect::<Vec<_>>().join(".")
            })
        }).collect()
    }
}
