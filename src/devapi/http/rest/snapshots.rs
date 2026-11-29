//! Snapshots as resources: `POST /windows/{window}/snapshots` creates one (`201 Created` with its
//! `Location`), `GET /snapshots/{id}` serves the PNG or its JSON metadata (content negotiation,
//! with the SHA-256 as `ETag`), `DELETE` forgets it.

use super::{call, ok, typed_query, with};
use crate::devapi::catalogue::ELEMENT_QUERY;
use crate::devapi::http::{ApiError, Http, JsonBody};
use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::{json, Value};
use std::collections::HashMap;

/// Keys that make a snapshot a region capture.
const REGION_KEYS: &[&str] = &["x", "y", "width", "height"];

pub(super) fn routes() -> Router<Http> {
    Router::new()
        .route("/windows/{window}/snapshots", post(create))
        .route("/snapshots", get(|State(h): State<Http>| async move { call(&h, "snapshot.list", Value::Null).await.map(ok) }))
        .route("/snapshots/{id}", get(read).delete(remove))
        .route("/snapshots/{a}/comparisons/{b}", get(compare))
}

/// The capture method a body asks for: an element query, a region, or the whole window.
fn method_of(body: &Value) -> &'static str {
    if ELEMENT_QUERY.iter().any(|field| body.get(field.name).is_some()) {
        "snapshot.element"
    } else if REGION_KEYS.iter().any(|key| body.get(key).is_some()) {
        "snapshot.region"
    } else {
        "snapshot.window"
    }
}

async fn create(State(http): State<Http>, Path(window): Path<String>, JsonBody(body): JsonBody) -> Result<Response, ApiError> {
    let method = method_of(&body);
    let meta = call(&http, method, with(body, "window", window)).await?;
    let location = meta.get("url").and_then(Value::as_str).and_then(|url| HeaderValue::from_str(url).ok());
    let mut response = (StatusCode::CREATED, Json(meta)).into_response();
    if let Some(location) = location {
        response.headers_mut().insert(header::LOCATION, location);
    }
    Ok(response)
}

/// Whether the client prefers JSON metadata over the PNG.
fn wants_json(headers: &HeaderMap, query: &HashMap<String, String>) -> bool {
    if let Some(format) = query.get("format") {
        return format == "json";
    }
    let accept = headers.get(header::ACCEPT).and_then(|v| v.to_str().ok()).unwrap_or("*/*").to_ascii_lowercase();
    accept.contains("json") && !accept.split(',').next().is_some_and(|first| first.contains("image/"))
}

async fn read(State(http): State<Http>, Path(id): Path<String>, Query(query): Query<HashMap<String, String>>, headers: HeaderMap) -> Result<Response, ApiError> {
    let stored = http.dispatcher.stored(&id)?;
    if wants_json(&headers, &query) {
        let inline = query.get("inline").is_some_and(|v| v != "false");
        return Ok(ok(call(&http, "snapshot.get", json!({ "id": id, "inline": inline })).await?));
    }
    let etag = format!("\"{}\"", stored.meta.get("sha256").and_then(Value::as_str).unwrap_or_default());
    let matches = headers.get(header::IF_NONE_MATCH).and_then(|v| v.to_str().ok()).is_some_and(|given| given.split(',').any(|tag| tag.trim() == etag || tag.trim() == "*"));
    let mut response = if matches { StatusCode::NOT_MODIFIED.into_response() } else { stored.png.clone().into_response() };
    let headers = response.headers_mut();
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static("image/png"));
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("private, no-cache"));
    if let Ok(etag) = HeaderValue::from_str(&etag) {
        headers.insert(header::ETAG, etag);
    }
    Ok(response)
}

async fn remove(State(http): State<Http>, Path(id): Path<String>) -> Result<Response, ApiError> {
    call(&http, "snapshot.delete", json!({ "id": id })).await?;
    Ok(StatusCode::NO_CONTENT.into_response())
}

async fn compare(State(http): State<Http>, Path((a, b)): Path<(String, String)>, Query(query): Query<HashMap<String, String>>) -> Result<Response, ApiError> {
    let params = with(with(typed_query("snapshot.compare", &query)?, "a", a), "b", b);
    Ok(ok(call(&http, "snapshot.compare", params).await?))
}
