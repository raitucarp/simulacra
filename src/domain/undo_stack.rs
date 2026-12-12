//! A snapshot command stack (U-07): each change keeps what stood before it, so Undo puts the
//! last snapshot back and Redo takes it forward again. A run of small changes of one kind
//! (typing a label, nudging with the arrows) can share one step, so one Undo takes the whole
//! run back. The stack holds at most [`DEPTH`] steps; the oldest go first.

/// The most steps kept.
pub const DEPTH: usize = 100;

/// Undo and Redo over snapshots of `T`.
#[derive(Debug, Clone, PartialEq)]
pub struct UndoStack<T> {
    past: Vec<T>,
    future: Vec<T>,
    /// The kind of the last change, while a run of that kind may still grow.
    run: Option<&'static str>,
}

impl<T> Default for UndoStack<T> {
    fn default() -> Self {
        Self { past: Vec::new(), future: Vec::new(), run: None }
    }
}

impl<T: Clone> UndoStack<T> {
    /// Keeps `before`, the state ahead of a change; a change ends what Redo could bring back.
    pub fn record(&mut self, before: T) {
        self.run = None;
        self.push(before);
    }

    /// Keeps `before` unless the last change was of the same `run` kind, so the run stays one
    /// step.
    pub fn record_run(&mut self, run: &'static str, before: T) {
        if self.run != Some(run) {
            self.push(before);
        }
        self.run = Some(run);
    }

    fn push(&mut self, before: T) {
        self.past.push(before);
        if self.past.len() > DEPTH {
            self.past.remove(0);
        }
        self.future.clear();
    }

    /// The state to go back to from `current`, which Redo can bring back.
    pub fn undo(&mut self, current: T) -> Option<T> {
        let back = self.past.pop()?;
        self.future.push(current);
        self.run = None;
        Some(back)
    }

    /// The state Undo left, from `current`.
    pub fn redo(&mut self, current: T) -> Option<T> {
        let forward = self.future.pop()?;
        self.past.push(current);
        self.run = None;
        Some(forward)
    }

    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }

    /// How many steps Undo can take.
    pub fn depth(&self) -> usize {
        self.past.len()
    }

    /// Forgets every step (another board opened).
    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::{UndoStack, DEPTH};

    #[test]
    fn undo_and_redo_walk_the_snapshots() {
        let mut stack = UndoStack::default();
        stack.record(1);
        stack.record(2);
        assert_eq!(stack.undo(3), Some(2));
        assert_eq!(stack.undo(2), Some(1));
        assert_eq!(stack.undo(1), None);
        assert_eq!(stack.redo(1), Some(2));
        assert_eq!(stack.redo(2), Some(3));
        assert!(!stack.can_redo() && stack.can_undo());
    }

    #[test]
    fn a_new_change_ends_redo_and_a_run_is_one_step() {
        let mut stack = UndoStack::default();
        stack.record(1);
        assert_eq!(stack.undo(2), Some(1));
        stack.record(1);
        assert!(!stack.can_redo(), "a change after Undo drops what Redo held");
        stack.record_run("label", 5);
        stack.record_run("label", 6);
        assert_eq!(stack.undo(7), Some(5), "the run is taken back whole");
        assert_eq!(stack.undo(5), Some(1));
    }

    #[test]
    fn the_stack_keeps_only_its_depth() {
        let mut stack = UndoStack::default();
        (0..DEPTH + 5).for_each(|step| stack.record(step));
        let mut count = 0;
        while stack.undo(0).is_some() {
            count += 1;
        }
        assert_eq!(count, DEPTH);
    }
}
