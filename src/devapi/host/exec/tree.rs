//! `ui.*`: the tree, finding elements, one element, the dump and the diff. Each draws a fresh
//! frame first, so the registry describes the UI as it is now.

use super::collect::collect;
use super::window::{render_frame, with_window};
use crate::devapi::error::{DevError, DevResult};
use crate::devapi::params::Params;
use crate::devapi::uitree::{diff, dump, resolve_one, search, split_path, ElementQuery, Node};
use gpui_kit::{App, Window};
use serde_json::Value;

pub fn call(name: &str, params: &Params, cx: &mut App) -> DevResult<Value> {
    with_window(params.window(), cx, |window, cx| {
        render_frame(window, cx);
        let nodes = within_root(collect(window), params)?;
        match name {
            "ui.tree" => Ok(tree(&nodes, params)),
            "ui.find" => {
                let query = ElementQuery::from_params(params);
                let found = search(&nodes, &query, params.bool("visibleOnly").unwrap_or(false));
                let found: Vec<&Node> = match query.index {
                    Some(index) => found.into_iter().skip(index).take(1).collect(),
                    None => found,
                };
                Ok(Value::from(found.iter().map(|node| node.to_json()).collect::<Vec<_>>()))
            }
            "ui.get" => get(&nodes, params.req_str("path")?),
            "ui.dump" => Ok(dump(&nodes, params.bool("bounds").unwrap_or(true))),
            "ui.diff" => {
                let actual = dump(&nodes, true);
                let expected = params.value("expected").cloned().unwrap_or(Value::Null);
                Ok(diff(&expected, &actual, &params.strs("ignore"), params.f64("tolerance").unwrap_or(0.0)))
            }
            other => Err(DevError::internal(format!("{other} is not a ui method"))),
        }
    })
}

/// The registered elements of `window` now (a fresh frame is drawn).
pub fn nodes_now(window: &mut Window, cx: &mut App) -> Vec<Node> {
    render_frame(window, cx);
    collect(window)
}

/// Only the `root` element and what lies inside it, when `root` is given.
fn within_root(nodes: Vec<Node>, params: &Params) -> DevResult<Vec<Node>> {
    let Some(selector) = params.str("root") else { return Ok(nodes) };
    let query = ElementQuery { target: split_path(selector), ..Default::default() };
    let root = resolve_one(&nodes, &query)?.clone();
    Ok(nodes.into_iter().filter(|node| node.segments == root.segments || root.contains(node)).collect())
}

fn tree(nodes: &[Node], params: &Params) -> Value {
    let visible_only = params.bool("visibleOnly").unwrap_or(false);
    let with_text = params.bool("withText").unwrap_or(true);
    let list: Vec<Value> = nodes
        .iter()
        .filter(|node| !visible_only || node.visible)
        .map(|node| {
            let mut json = node.to_json();
            if !with_text {
                json["text"] = Value::Null;
            }
            json
        })
        .collect();
    Value::from(list)
}

fn get(nodes: &[Node], path: &str) -> DevResult<Value> {
    let wanted = split_path(path);
    let node = nodes.iter().find(|node| node.segments == wanted).ok_or_else(|| DevError::not_found(format!("no element at `{path}`")))?;
    Ok(node.to_json())
}
