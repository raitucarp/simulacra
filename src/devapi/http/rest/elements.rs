//! A window's elements, its UI dump and diffs, and the inputs and waits dispatched into it.

use super::{call, ok, typed_query, with};
use crate::devapi::catalogue::ELEMENT_QUERY;
use crate::devapi::error::DevError;
use crate::devapi::http::{ApiError, Http, JsonBody};
use axum::extract::{Path, Query, State};
use axum::response::Response;
use axum::routing::{get, post};
use axum::Router;
use serde_json::{json, Value};
use std::collections::HashMap;

/// Input kinds of `POST /windows/{window}/inputs` (`type`).
const INPUTS: &[&str] = &["click", "double_click", "right_click", "hover", "scroll", "drag", "key", "type"];
/// Wait kinds of `POST /windows/{window}/waits` (`for`).
const WAITS: &[&str] = &["frames", "idle", "element"];

pub(super) fn routes() -> Router<Http> {
    Router::new()
        .route("/windows/{window}/elements", get(elements))
        .route("/windows/{window}/elements/{*path}", get(element))
        .route("/windows/{window}/dump", get(dump))
        .route("/windows/{window}/diffs", post(diff))
        .route("/windows/{window}/inputs", post(|s: State<Http>, p: Path<String>, b: JsonBody| dispatch(s, p, b, "type", "input", INPUTS)))
        .route("/windows/{window}/waits", post(|s: State<Http>, p: Path<String>, b: JsonBody| dispatch(s, p, b, "for", "wait", WAITS)))
}

/// `GET /windows/{window}/elements`: the tree, or the matches of `?role=&label=&text=&id=&target=`.
async fn elements(State(http): State<Http>, Path(window): Path<String>, Query(query): Query<HashMap<String, String>>) -> Result<Response, ApiError> {
    let finding = ELEMENT_QUERY.iter().any(|field| query.contains_key(field.name));
    let method = if finding { "ui.find" } else { "ui.tree" };
    let params = with(typed_query(method, &query)?, "window", window);
    Ok(ok(call(&http, method, params).await?))
}

/// `GET /windows/{window}/elements/{path}`.
async fn element(State(http): State<Http>, Path((window, path)): Path<(String, String)>) -> Result<Response, ApiError> {
    Ok(ok(call(&http, "ui.get", json!({ "window": window, "path": path })).await?))
}

async fn dump(State(http): State<Http>, Path(window): Path<String>, Query(query): Query<HashMap<String, String>>) -> Result<Response, ApiError> {
    let params = with(typed_query("ui.dump", &query)?, "window", window);
    Ok(ok(call(&http, "ui.dump", params).await?))
}

/// `POST /windows/{window}/diffs` with `{expected, ignore?, tolerance?, root?}`.
async fn diff(State(http): State<Http>, Path(window): Path<String>, JsonBody(body): JsonBody) -> Result<Response, ApiError> {
    Ok(ok(call(&http, "ui.diff", with(body, "window", window)).await?))
}

/// `POST` of an input (`{type: "click", …}`) or a wait (`{for: "idle", …}`).
async fn dispatch(State(http): State<Http>, Path(window): Path<String>, JsonBody(body): JsonBody, key: &str, group: &str, kinds: &[&str]) -> Result<Response, ApiError> {
    let mut body = match body {
        Value::Object(map) => map,
        _ => return Err(DevError::invalid_params(format!("send a JSON object with `{key}`")).into()),
    };
    let kind = body.remove(key).and_then(|kind| kind.as_str().map(str::to_string)).unwrap_or_default();
    if !kinds.contains(&kind.as_str()) {
        return Err(DevError::invalid_params(format!("`{key}` must be one of {}", kinds.join(", "))).into());
    }
    let params = with(Value::Object(body), "window", window);
    Ok(ok(call(&http, &format!("{group}.{kind}"), params).await?))
}
