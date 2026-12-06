//! [`ModifierStack`]: the non-destructive stack of a post's text, applied top to bottom.

use super::params::{ParamValue, Params};
use super::registry::get;
use serde::{Deserialize, Serialize};

fn yes() -> bool {
    true
}

/// One operator in the stack, with its values.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Modifier {
    /// Stable within its stack (element ids, the UI's handle).
    pub id: u32,
    /// The operator's key (an unknown key is skipped when the stack runs).
    pub op: String,
    #[serde(default)]
    pub params: Params,
    #[serde(default = "yes")]
    pub enabled: bool,
    #[serde(default)]
    pub collapsed: bool,
}

/// The stack, in the order it applies.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ModifierStack {
    pub modifiers: Vec<Modifier>,
    /// The id the next modifier gets.
    next_id: u32,
}

impl ModifierStack {
    pub fn is_empty(&self) -> bool {
        self.modifiers.is_empty()
    }

    /// Adds operator `op` (at its defaults) to the bottom; its id, or `None` for an unknown key.
    pub fn push(&mut self, op: &str) -> Option<u32> {
        let params = get(op)?.defaults();
        let id = self.next_id.max(self.modifiers.iter().map(|modifier| modifier.id + 1).max().unwrap_or(0));
        self.next_id = id + 1;
        self.modifiers.push(Modifier { id, op: op.to_string(), params, enabled: true, collapsed: false });
        Some(id)
    }

    fn position(&self, id: u32) -> Option<usize> {
        self.modifiers.iter().position(|modifier| modifier.id == id)
    }

    pub fn get_mut(&mut self, id: u32) -> Option<&mut Modifier> {
        self.modifiers.iter_mut().find(|modifier| modifier.id == id)
    }

    pub fn remove(&mut self, id: u32) {
        self.modifiers.retain(|modifier| modifier.id != id);
    }

    /// Moves modifier `id` one place up (`-1`) or down (`1`); `false` at either end.
    pub fn move_by(&mut self, id: u32, step: isize) -> bool {
        let Some(at) = self.position(id) else { return false };
        let to = at as isize + step;
        if to < 0 || to as usize >= self.modifiers.len() {
            return false;
        }
        self.modifiers.swap(at, to as usize);
        true
    }

    pub fn toggle(&mut self, id: u32) {
        if let Some(modifier) = self.get_mut(id) {
            modifier.enabled = !modifier.enabled;
        }
    }

    pub fn fold(&mut self, id: u32) {
        if let Some(modifier) = self.get_mut(id) {
            modifier.collapsed = !modifier.collapsed;
        }
    }

    pub fn set_param(&mut self, id: u32, key: &str, value: ParamValue) {
        if let Some(modifier) = self.get_mut(id) {
            modifier.params.set(key, value);
        }
    }

    /// Takes modifier `id` and every one above it out of the stack (what "Apply" bakes in).
    pub fn take_through(&mut self, id: u32) -> Vec<Modifier> {
        match self.position(id) {
            Some(at) => self.modifiers.drain(..=at).collect(),
            None => Vec::new(),
        }
    }
}
