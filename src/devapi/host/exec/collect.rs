//! Reading the element registry of a window's last frame (gpui-base's test support) into
//! [`Node`]s: path, accessibility facts, bounds, visibility, focus and the text painted inside.

use crate::devapi::uitree::{sort_nodes, Node};
use gpui_kit::base::test_support::{has_observed_focus, snapshots, texts, ElementSnapshot};
use gpui_kit::{ElementId, Window};
use std::collections::HashMap;

/// Characters of painted text kept per element.
const MAX_TEXT: usize = 2000;

/// Every registered element of the last frame, in screen order.
pub fn collect(window: &Window) -> Vec<Node> {
    let raw = snapshots(window);
    let mut nodes: Vec<Node> = raw.iter().map(node_of).collect();
    attach_texts(window, &mut nodes);
    let paths: Vec<&[ElementId]> = raw.iter().map(ElementSnapshot::path).collect();
    mark_focus(window, &paths, &mut nodes);
    sort_nodes(&mut nodes);
    nodes
}

fn node_of(snapshot: &ElementSnapshot) -> Node {
    let bounds = snapshot.bounds();
    let text = |value: Option<&str>| value.map(str::to_string);
    Node {
        segments: snapshot.path().iter().map(ToString::to_string).collect(),
        stable: snapshot.path().iter().filter(|id| is_stable(id)).map(ToString::to_string).collect(),
        role: snapshot.role().map(role_name),
        label: text(snapshot.label()),
        value: text(snapshot.value()),
        description: text(snapshot.description()),
        placeholder: text(snapshot.placeholder()),
        text: String::new(),
        checked: snapshot.checked(),
        selected: snapshot.selected(),
        expanded: snapshot.expanded(),
        disabled: snapshot.disabled().unwrap_or(false),
        visible: snapshot.visible(),
        focused: false,
        bounds: (f64::from(f32::from(bounds.origin.x)), f64::from(f32::from(bounds.origin.y)), f64::from(f32::from(bounds.size.width)), f64::from(f32::from(bounds.size.height))),
    }
}

/// Whether a path segment names the element across runs (view ids and uuids do not).
fn is_stable(id: &ElementId) -> bool {
    !matches!(id, ElementId::View(_) | ElementId::Uuid(_))
}

/// `CheckBox` → `check_box`.
fn role_name(role: gpui_kit::Role) -> String {
    let debug = format!("{role:?}");
    let mut out = String::with_capacity(debug.len() + 4);
    for (i, c) in debug.chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            out.push('_');
        }
        out.extend(c.to_lowercase());
    }
    out
}

/// Gives every element the visible text painted inside it.
fn attach_texts(window: &Window, nodes: &mut [Node]) {
    let index: HashMap<Vec<String>, usize> = nodes.iter().enumerate().map(|(at, node)| (node.segments.clone(), at)).collect();
    for painted in texts(window).iter().filter(|t| t.visible() && !t.text().trim().is_empty()) {
        let segments: Vec<String> = painted.path().iter().map(ToString::to_string).collect();
        for depth in 1..=segments.len() {
            if let Some(&at) = index.get(&segments[..depth]) {
                let text = &mut nodes[at].text;
                if text.len() < MAX_TEXT {
                    if !text.is_empty() {
                        text.push(' ');
                    }
                    text.push_str(painted.text().trim());
                }
            }
        }
    }
}

/// Marks the elements holding or containing keyboard focus, asking only along focused branches.
fn mark_focus(window: &Window, paths: &[&[ElementId]], nodes: &mut [Node]) {
    let members: Vec<usize> = (0..paths.len()).collect();
    descend(window, &[], &members, paths, nodes);
}

fn descend(window: &Window, prefix: &[ElementId], members: &[usize], paths: &[&[ElementId]], nodes: &mut [Node]) {
    if members.is_empty() || !has_observed_focus(window, prefix) {
        return;
    }
    let mut children: Vec<(ElementId, Vec<usize>)> = Vec::new();
    for &at in members {
        if paths[at].len() == prefix.len() {
            nodes[at].focused = true;
            continue;
        }
        let next = &paths[at][prefix.len()];
        match children.iter_mut().find(|(id, _)| id == next) {
            Some((_, group)) => group.push(at),
            None => children.push((next.clone(), vec![at])),
        }
    }
    for (id, group) in children {
        let mut deeper = prefix.to_vec();
        deeper.push(id);
        descend(window, &deeper, &group, paths, nodes);
    }
}
