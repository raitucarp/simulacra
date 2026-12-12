//! Moving a chain entry one place up or down without dragging (P15): the entry, with what is
//! nested under it, swaps places with the block of its neighbour.

use super::chain::subtree;
use super::spec::PublicationSpec;

/// Where the entry at `index` (with its nested entries) starts after moving up and after
/// moving down, read from every entry's depth; `None` where it cannot move.
pub fn step_targets(depths: &[u8], index: usize) -> (Option<usize>, Option<usize>) {
    let Some(&depth) = depths.get(index) else { return (None, None) };
    let block_end = |at: usize| depths[at + 1..].iter().position(|d| *d <= depths[at]).map_or(depths.len(), |n| at + 1 + n);
    let up = depths[..index].iter().rposition(|d| *d <= depth);
    let next = block_end(index);
    let down = (next < depths.len()).then(|| index + (block_end(next) - next));
    (up, down)
}

impl PublicationSpec {
    /// Moves the entry at `index` (and its nested entries) above the block before it: the
    /// nearest entry above at its own level or higher. `false` at the top.
    pub fn move_up(&mut self, index: usize) -> bool {
        let Some(depth) = self.entries.get(index).map(|entry| entry.depth) else { return false };
        let above = self.entries[..index].iter().rposition(|entry| entry.depth <= depth);
        above.is_some_and(|to| self.move_entry(index, to))
    }

    /// Moves the entry at `index` (and its nested entries) below the block after it. `false`
    /// when nothing follows it.
    pub fn move_down(&mut self, index: usize) -> bool {
        let next = subtree(&self.entries, index).end;
        if index >= self.entries.len() || next >= self.entries.len() {
            return false;
        }
        let to = subtree(&self.entries, next).end;
        self.move_entry(index, to)
    }
}
