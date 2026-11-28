//! The REST façade under `/api/v1`: resources (windows, their elements, routes, snapshots,
//! inputs, commands, actions, settings, posts, networks, events), each verb reaching a catalogue
//! method through the shared dispatcher. Errors are RFC 9457 problem documents.

mod app;
mod data;
mod elements;
mod events;
mod query;
mod snapshots;
mod windows;

pub use query::typed_query;

use super::problem::ApiError;
use super::Http;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde_json::{json, Map, Value};

/// Every REST route (relative to `/api/v1`).
pub fn routes() -> Router<Http> {
    Router::new()
        .route("/", get(index))
        .merge(app::routes())
        .merge(windows::routes())
        .merge(elements::routes())
        .merge(snapshots::routes())
        .merge(data::routes())
        .merge(events::routes())
}

/// Calls `method` through the dispatcher.
pub(super) async fn call(http: &Http, method: &str, params: Value) -> Result<Value, ApiError> {
    http.dispatcher.call(method, params).await.map_err(ApiError)
}

/// `200 OK` with `value`.
pub(super) fn ok(value: Value) -> Response {
    Json(value).into_response()
}

/// `body` (an object, or nothing) with `key` set to `value`.
pub(super) fn with(body: Value, key: &str, value: impl Into<Value>) -> Value {
    let mut map = match body {
        Value::Object(map) => map,
        _ => Map::new(),
    };
    map.insert(key.to_string(), value.into());
    Value::Object(map)
}

/// `GET /api/v1`: links to every collection and document.
async fn index() -> Response {
    ok(json!({
        "name": "Simulacra developer API",
        "apiVersion": crate::devapi::catalogue::API_VERSION,
        "_links": {
            "self": { "href": "/api/v1" }, "app": { "href": "/api/v1/app" }, "health": { "href": "/api/v1/health" },
            "windows": { "href": "/api/v1/windows" }, "main": { "href": "/api/v1/windows/main" },
            "elements": { "href": "/api/v1/windows/main/elements" }, "route": { "href": "/api/v1/windows/main/route" },
            "snapshots": { "href": "/api/v1/snapshots" }, "commands": { "href": "/api/v1/commands" }, "actions": { "href": "/api/v1/actions" },
            "settings": { "href": "/api/v1/settings" }, "state": { "href": "/api/v1/state" }, "posts": { "href": "/api/v1/posts" },
            "networks": { "href": "/api/v1/networks" }, "events": { "href": "/api/v1/events" },
            "openapi": { "href": "/api/v1/openapi.json" }, "openrpc": { "href": "/api/v1/openrpc.json" },
            "graphql": { "href": "/graphql" }, "graphqlSchema": { "href": "/graphql/schema.graphql" }, "rpc": { "href": "/rpc" }, "ws": { "href": "/ws" },
        }
    }))
}

/// `GET /`: the same links.
pub async fn root() -> Response {
    index().await
}
