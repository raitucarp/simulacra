//! Element queries: a selector (path segments matched in order, the last one last), the exact id,
//! the label, the role, painted text and which match. All given criteria must hold.

use super::{split_path, Node};
use crate::devapi::error::{DevError, DevResult, ErrorKind};
use crate::devapi::params::Params;
use serde_json::json;

/// Candidates listed when a target is ambiguous or missing.
const MAX_CANDIDATES: usize = 12;

/// What to look for.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ElementQuery {
    pub target: Vec<String>,
    pub id: Option<String>,
    pub label: Option<String>,
    pub role: Option<String>,
    pub text: Option<String>,
    pub index: Option<usize>,
}

impl ElementQuery {
    /// The query in `params` (`target`, `id`, `label`, `role`, `text`, `index`).
    pub fn from_params(params: &Params) -> Self {
        Self::from_selector(params, "target")
    }

    /// The query with its selector read from `key` (`to` names a drag's drop target).
    pub fn from_selector(params: &Params, key: &str) -> Self {
        let lower = |name: &str| params.str(name).map(str::to_lowercase);
        Self {
            target: params.str(key).map(split_path).unwrap_or_default(),
            id: params.str("id").map(str::to_string),
            label: lower("label"),
            role: lower("role"),
            text: lower("text"),
            index: params.i64("index").and_then(|i| usize::try_from(i).ok()),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.target.is_empty() && self.id.is_none() && self.label.is_none() && self.role.is_none() && self.text.is_none()
    }

    /// Whether `node` meets every criterion.
    pub fn matches(&self, node: &Node) -> bool {
        let contains = |have: &Option<String>, want: &Option<String>| want.as_ref().is_none_or(|want| have.as_ref().is_some_and(|have| have.to_lowercase().contains(want)));
        self.selector_matches(&node.segments)
            && self.id.as_ref().is_none_or(|id| node.segments.last() == Some(id))
            && self.role.as_ref().is_none_or(|role| node.role.as_deref() == Some(role.as_str()))
            && contains(&node.label, &self.label)
            && self.text.as_ref().is_none_or(|text| node.text.to_lowercase().contains(text))
    }

    /// The selector's segments appear in `segments` in order, its last one last.
    fn selector_matches(&self, segments: &[String]) -> bool {
        let Some(last) = self.target.last() else { return true };
        if segments.last() != Some(last) {
            return false;
        }
        let mut wanted = self.target[..self.target.len() - 1].iter().peekable();
        for segment in &segments[..segments.len() - 1] {
            if wanted.peek() == Some(&segment) {
                wanted.next();
            }
        }
        wanted.peek().is_none()
    }
}

/// Every node matching `query` (in `nodes`' order). A text query keeps only the innermost
/// matches: the ancestors of a match contain its text too.
pub fn search<'a>(nodes: &'a [Node], query: &ElementQuery, visible_only: bool) -> Vec<&'a Node> {
    let found: Vec<&Node> = nodes.iter().filter(|node| (!visible_only || node.visible) && query.matches(node)).collect();
    if query.text.is_none() {
        return found;
    }
    found.iter().copied().filter(|node| !found.iter().any(|other| node.contains(other))).collect()
}

/// The one visible node `query` targets: its `index`-th match, or its only match.
pub fn resolve_one<'a>(nodes: &'a [Node], query: &ElementQuery) -> DevResult<&'a Node> {
    if query.is_empty() {
        return Err(DevError::invalid_params("give a target: `target`, `id`, `label`, `role` or `text` (or `x` and `y`)"));
    }
    let found = search(nodes, query, true);
    let candidates = |list: &[&Node]| json!({ "candidates": list.iter().take(MAX_CANDIDATES).map(|node| node.path()).collect::<Vec<_>>() });
    match (query.index, found.len()) {
        (Some(index), _) => found.get(index).copied().ok_or_else(|| DevError::not_found(format!("only {} visible matches", found.len())).with_data(candidates(&found))),
        (None, 1) => Ok(found[0]),
        (None, 0) => {
            let hidden = search(nodes, query, false);
            let why = if hidden.is_empty() { "no element matches" } else { "the matching elements are not visible" };
            Err(DevError::not_found(why).with_data(candidates(&hidden)))
        }
        (None, n) => Err(DevError::new(ErrorKind::Ambiguous, format!("{n} visible elements match; narrow the query or pass `index`")).with_data(candidates(&found))),
    }
}
