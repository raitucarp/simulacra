//! Commands and their runs, gpui actions and their dispatches, settings, fixtures and the store
//! (state, posts with `Link` paging, networks).

use super::{call, ok, typed_query, with};
use crate::devapi::http::{ApiError, Http, JsonBody};
use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderValue};
use axum::response::Response;
use axum::routing::{get, post, put};
use axum::Router;
use serde_json::{json, Value};
use std::collections::HashMap;

pub(super) fn routes() -> Router<Http> {
    Router::new()
        .route("/commands", get(|State(h): State<Http>| list(h, "commands.list")))
        .route("/commands/{key}/runs", post(run_command))
        .route("/actions", get(|State(h): State<Http>| list(h, "actions.list")))
        .route("/actions/{name}/dispatches", post(dispatch_action))
        .route("/settings", get(|State(h): State<Http>| list(h, "settings.get")).patch(patch_settings))
        .route("/fixtures/{name}", put(load_fixture))
        .route("/files/imports", post(import_files))
        .route("/state", get(|State(h): State<Http>| list(h, "state.summary")))
        .route("/posts", get(posts))
        .route("/posts/{id}", get(post_by_id))
        .route("/networks", get(|State(h): State<Http>| list(h, "networks.list")))
        .route("/networks/active", put(select_network))
}

async fn list(http: Http, method: &'static str) -> Result<Response, ApiError> {
    Ok(ok(call(&http, method, Value::Null).await?))
}

/// `POST /commands/{key}/runs` (optionally `{window}`).
async fn run_command(State(http): State<Http>, Path(key): Path<String>, JsonBody(body): JsonBody) -> Result<Response, ApiError> {
    Ok(ok(call(&http, "commands.run", with(body, "key", key)).await?))
}

/// `POST /actions/{name}/dispatches` with `{data?, window?}`.
async fn dispatch_action(State(http): State<Http>, Path(name): Path<String>, JsonBody(body): JsonBody) -> Result<Response, ApiError> {
    Ok(ok(call(&http, "actions.dispatch", with(body, "name", name)).await?))
}

/// `PATCH /settings` with a JSON merge patch.
async fn patch_settings(State(http): State<Http>, JsonBody(patch): JsonBody) -> Result<Response, ApiError> {
    Ok(ok(call(&http, "settings.set", json!({ "patch": patch })).await?))
}

/// `PUT /fixtures/{name}` (optionally `{now}`).
async fn load_fixture(State(http): State<Http>, Path(name): Path<String>, JsonBody(body): JsonBody) -> Result<Response, ApiError> {
    Ok(ok(call(&http, "fixtures.load", with(body, "name", name)).await?))
}

/// `POST /files/imports` with `{paths}`: files handed to the window as if dropped on it.
async fn import_files(State(http): State<Http>, JsonBody(body): JsonBody) -> Result<Response, ApiError> {
    Ok(ok(call(&http, "files.import", body).await?))
}

async fn post_by_id(State(http): State<Http>, Path(id): Path<String>) -> Result<Response, ApiError> {
    Ok(ok(call(&http, "posts.get", json!({ "id": id })).await?))
}

async fn select_network(State(http): State<Http>, JsonBody(body): JsonBody) -> Result<Response, ApiError> {
    Ok(ok(call(&http, "networks.select", json!({ "id": body.get("id") })).await?))
}

/// `GET /posts?network=&offset=&limit=`, with `Link: <…>; rel="next"` while pages are full.
async fn posts(State(http): State<Http>, Query(query): Query<HashMap<String, String>>) -> Result<Response, ApiError> {
    let params = typed_query("posts.list", &query)?;
    let offset = params.get("offset").and_then(Value::as_i64).unwrap_or(0).max(0);
    let limit = params.get("limit").and_then(Value::as_i64).unwrap_or(50).clamp(1, 500);
    let page = call(&http, "posts.list", params.clone()).await?;
    let count = page.as_array().map_or(0, Vec::len) as i64;
    let network = params.get("network").and_then(Value::as_str).map(|n| format!("&network={n}")).unwrap_or_default();
    let link = |offset: i64, rel: &str| format!("</api/v1/posts?offset={offset}&limit={limit}{network}>; rel=\"{rel}\"");
    let mut links = Vec::new();
    if count == limit {
        links.push(link(offset + limit, "next"));
    }
    if offset > 0 {
        links.push(link((offset - limit).max(0), "prev"));
    }
    let mut response = ok(page);
    if let Ok(value) = HeaderValue::from_str(&links.join(", ")) {
        if !links.is_empty() {
            response.headers_mut().insert(header::LINK, value);
        }
    }
    Ok(response)
}
