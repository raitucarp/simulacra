//! `/windows`: windows, their size and appearance, and where the main window is (its route),
//! plus opening the composer, the palette and menus.

use super::{call, ok, with};
use crate::devapi::error::DevError;
use crate::devapi::http::{ApiError, Http, JsonBody};
use axum::extract::{Path, State};
use axum::response::Response;
use axum::routing::{get, post};
use axum::Router;
use serde_json::{json, Map, Value};

/// Appearance keys a `PATCH /windows/{window}` may carry.
const APPEARANCE_KEYS: &[&str] = &["mode", "palette", "density", "typeScale", "locale", "reducedMotion"];

pub(super) fn routes() -> Router<Http> {
    Router::new()
        .route("/windows", get(|State(h): State<Http>| async move { call(&h, "windows.list", Value::Null).await.map(ok) }))
        .route("/windows/{window}", get(window).patch(patch_window))
        .route("/windows/{window}/appearance", get(appearance).patch(patch_appearance))
        .route("/windows/{window}/route", get(route).put(put_route))
        .route("/windows/{window}/composer", post(|s: State<Http>, p: Path<String>, b: JsonBody| open(s, p, b, "composer.open")))
        .route("/windows/{window}/palette", post(|s: State<Http>, p: Path<String>, b: JsonBody| open(s, p, b, "palette.open")))
        .route("/windows/{window}/menus", post(|s: State<Http>, p: Path<String>, b: JsonBody| open(s, p, b, "menu.open")))
}

async fn window(State(http): State<Http>, Path(window): Path<String>) -> Result<Response, ApiError> {
    Ok(ok(call(&http, "windows.get", json!({ "window": window })).await?))
}

/// `PATCH /windows/{window}`: `width` and `height` resize it; appearance keys restyle it.
async fn patch_window(State(http): State<Http>, Path(window): Path<String>, JsonBody(body): JsonBody) -> Result<Response, ApiError> {
    let body = body.as_object().cloned().ok_or_else(|| DevError::invalid_params("send a JSON object"))?;
    let (size, look): (Map<String, Value>, Map<String, Value>) = body.into_iter().partition(|(key, _)| key == "width" || key == "height");
    if let Some(key) = look.keys().find(|key| !APPEARANCE_KEYS.contains(&key.as_str())) {
        return Err(DevError::invalid_params(format!("a window has no `{key}` to change")).into());
    }
    if !size.is_empty() {
        call(&http, "windows.resize", with(Value::Object(size), "window", window.clone())).await?;
    }
    if !look.is_empty() {
        call(&http, "appearance.set", with(Value::Object(look), "window", window.clone())).await?;
    }
    Ok(ok(call(&http, "windows.get", json!({ "window": window })).await?))
}

async fn appearance(State(http): State<Http>, Path(window): Path<String>) -> Result<Response, ApiError> {
    Ok(ok(call(&http, "appearance.get", json!({ "window": window })).await?))
}

async fn patch_appearance(State(http): State<Http>, Path(window): Path<String>, JsonBody(body): JsonBody) -> Result<Response, ApiError> {
    Ok(ok(call(&http, "appearance.set", with(body, "window", window)).await?))
}

async fn route(State(http): State<Http>, Path(window): Path<String>) -> Result<Response, ApiError> {
    Ok(ok(call(&http, "nav.current", json!({ "window": window })).await?))
}

/// `PUT /windows/{window}/route`: `{tab}`, `{settingsTab}` (null closes Settings) or `{post}`.
async fn put_route(State(http): State<Http>, Path(window): Path<String>, JsonBody(body): JsonBody) -> Result<Response, ApiError> {
    let (method, params) = if let Some(tab) = body.get("tab") {
        ("nav.go", json!({ "window": window, "tab": tab, "page": body.get("page") }))
    } else if let Some(post) = body.get("post") {
        ("post.reveal", json!({ "window": window, "id": post }))
    } else if body.get("settingsTab").is_some_and(Value::is_null) {
        ("settings.close", json!({ "window": window }))
    } else if let Some(tab) = body.get("settingsTab") {
        ("settings.open", json!({ "window": window, "tab": tab }))
    } else {
        return Err(DevError::invalid_params("send `tab`, `settingsTab` (null closes Settings) or `post`").into());
    };
    Ok(ok(call(&http, method, params).await?))
}

/// `POST` of the composer, palette and menu resources.
async fn open(State(http): State<Http>, Path(window): Path<String>, JsonBody(body): JsonBody, method: &'static str) -> Result<Response, ApiError> {
    Ok(ok(call(&http, method, with(body, "window", window)).await?))
}
