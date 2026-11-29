//! `/app`, `/health` and the API's own documents.

use super::{call, ok, typed_query};
use crate::devapi::docs;
use crate::devapi::http::{ApiError, Http};
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::Value;
use std::collections::HashMap;

pub(super) fn routes() -> Router<Http> {
    Router::new()
        .route("/app", get(|State(h): State<Http>| simple(h, "app.info")))
        .route("/app/version", get(|State(h): State<Http>| simple(h, "app.version")))
        .route("/app/capabilities", get(|State(h): State<Http>| simple(h, "app.capabilities")))
        .route("/health", get(|State(h): State<Http>| simple(h, "app.health")))
        .route("/app/quit", post(quit))
        .route("/app/perf", get(perf))
        .route("/openrpc.json", get(|State(h): State<Http>| simple(h, "rpc.discover")))
        .route("/openapi.json", get(|| async { ok(docs::openapi()) }))
}

/// A parameterless method's result.
async fn simple(http: Http, method: &'static str) -> Result<Response, ApiError> {
    Ok(ok(call(&http, method, Value::Null).await?))
}

/// `GET /app/perf?frames=&window=`.
async fn perf(State(http): State<Http>, Query(query): Query<HashMap<String, String>>) -> Result<Response, ApiError> {
    Ok(ok(call(&http, "app.perf", typed_query("app.perf", &query)?).await?))
}

/// `POST /app/quit` → `202 Accepted` (the app quits right after answering).
async fn quit(State(http): State<Http>) -> Result<Response, ApiError> {
    let ack = call(&http, "app.quit", Value::Null).await?;
    Ok((StatusCode::ACCEPTED, Json(ack)).into_response())
}
