//! The store and the app's registries: the state summary, posts, networks, settings, commands
//! and gpui actions; fixtures are planned.

use super::nav::tab_id;
use super::window::{with_view, with_window};
use crate::devapi::error::{DevError, DevResult, ErrorKind};
use crate::devapi::params::Params;
use crate::domain::preferences::Preferences;
use crate::domain::{NetworkId, Post};
use crate::state::AppState;
use crate::ui::features::command_palette::{spec, CommandId, CommandKind};
use gpui_kit::App;
use serde_json::{json, Value};

/// Most posts one page holds.
const MAX_PAGE: i64 = 500;

pub fn call(name: &str, params: &Params, cx: &mut App) -> DevResult<Value> {
    match name {
        "commands.list" => Ok(commands()),
        "actions.list" => Ok(Value::from(cx.all_action_names().iter().map(|name| json!({ "name": name })).collect::<Vec<_>>())),
        "actions.dispatch" => dispatch_action(params, cx),
        "fixtures.load" => Err(DevError::new(ErrorKind::NotImplemented, "fixtures.load is not implemented yet; load demo data with the capture scripts for now")),
        _ => with_view(cx, |view, window, cx| match name {
            "state.summary" => Ok(summary(&view.state)),
            "posts.list" => posts(&view.state, params),
            "posts.get" => view.state.get_post(&crate::domain::PostId::new(params.req_str("id")?)).map(|post| post_json(&view.state, post)).ok_or_else(|| DevError::not_found("no such post")),
            "networks.list" => Ok(Value::from(view.state.networks.iter().map(|n| network_json(&view.state, n)).collect::<Vec<_>>())),
            "networks.select" => {
                let id = NetworkId::new(params.req_str("id")?);
                let network = view.state.networks.iter().find(|n| n.id == id).cloned().ok_or_else(|| DevError::not_found("no such network"))?;
                view.select_network(id, window, cx);
                Ok(network_json(&view.state, &network))
            }
            "settings.get" => serde_json::to_value(view.state.preferences()).map_err(|err| DevError::internal(err.to_string())),
            "settings.set" => {
                let mut current = serde_json::to_value(view.state.preferences()).map_err(|err| DevError::internal(err.to_string()))?;
                merge_patch(&mut current, params.value("patch").cloned().unwrap_or(Value::Null));
                let next: Preferences = serde_json::from_value(current).map_err(|err| DevError::invalid_params(format!("not valid preferences: {err}")))?;
                view.apply_preferences(next, window, cx);
                serde_json::to_value(view.state.preferences()).map_err(|err| DevError::internal(err.to_string()))
            }
            other => Err(DevError::internal(format!("{other} is not a data method"))),
        }),
    }
}

/// RFC 7396: objects merge key by key, `null` removes, anything else replaces.
pub fn merge_patch(target: &mut Value, patch: Value) {
    let Value::Object(patch) = patch else {
        *target = patch;
        return;
    };
    if !target.is_object() {
        *target = json!({});
    }
    if let Some(map) = target.as_object_mut() {
        for (key, value) in patch {
            if value.is_null() {
                map.remove(&key);
            } else {
                merge_patch(map.entry(key).or_insert(Value::Null), value);
            }
        }
    }
}

fn commands() -> Value {
    let list = CommandId::ALL.iter().map(|id| {
        let spec = spec(*id);
        let kind = if spec.kind == CommandKind::Screen { "screen" } else { "action" };
        json!({ "key": id.wire_key(), "title": spec.title(), "kind": kind, "runnable": spec.is_runnable(), "listed": spec.is_listed() })
    });
    Value::from(list.collect::<Vec<_>>())
}

fn dispatch_action(params: &Params, cx: &mut App) -> DevResult<Value> {
    let name = params.req_str("name")?;
    let action = cx.build_action(name, params.value("data").cloned()).map_err(|err| DevError::invalid_params(format!("cannot build `{name}`: {err}")))?;
    with_window(params.window(), cx, |window, cx| {
        window.dispatch_action(action, cx);
        Ok(json!({ "ok": true, "message": format!("dispatched {name}") }))
    })
}

fn summary(state: &AppState) -> Value {
    json!({
        "activeNetwork": state.active_network_id.as_str(), "activeProfile": state.active_profile_id.as_str(), "activeTab": tab_id(state.active_tab),
        "networks": state.networks.len(), "posts": state.posts.len(), "profiles": state.user_profiles.len(), "documents": state.documents.len(),
    })
}

fn posts(state: &AppState, params: &Params) -> DevResult<Value> {
    let network = params.str("network").map(NetworkId::new).unwrap_or_else(|| state.active_network_id.clone());
    let offset = params.i64("offset").unwrap_or(0).max(0) as usize;
    let limit = params.i64("limit").unwrap_or(50).clamp(1, MAX_PAGE) as usize;
    let page = state.posts.iter().filter(|post| post.network_id == network).skip(offset).take(limit);
    Ok(Value::from(page.map(|post| post_json(state, post)).collect::<Vec<_>>()))
}

fn post_json(state: &AppState, post: &Post) -> Value {
    let author = state.authored(post).author.name;
    json!({
        "id": post.id.as_str(), "networkId": post.network_id.as_str(), "authorId": post.author_id.as_str(), "authorName": author,
        "content": post.content, "createdAt": post.created_at.to_string(), "replyToId": post.reply_to_id.as_ref().map(|id| id.as_str()),
        "quoteId": post.quote_id.as_ref().map(|id| id.as_str()), "likes": post.likes, "repliesCount": post.replies_count,
    })
}

fn network_json(state: &AppState, network: &crate::domain::Network) -> Value {
    json!({
        "id": network.id.as_str(), "name": network.name, "slug": network.slug, "description": network.description,
        "active": network.id == state.active_network_id, "docCount": network.doc_count, "agentCount": network.agent_count,
    })
}
