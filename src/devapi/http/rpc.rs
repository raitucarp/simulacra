//! JSON-RPC 2.0 over HTTP: `POST /rpc` with one request or a batch; only notifications answer
//! `204 No Content`. JSON-RPC errors travel in a `200` response, as the protocol has it.

use super::Http;
use crate::devapi::error::{DevError, ErrorKind};
use crate::devapi::limits::MAX_BODY_BYTES;
use crate::devapi::rpc::{error_response, Session};
use axum::body::Bytes;
use axum::extract::State;
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::Value;

pub async fn rpc(State(http): State<Http>, headers: HeaderMap, body: Bytes) -> Response {
    let content_type = headers.get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or_default();
    if !super::body::is_json(content_type) {
        let err = DevError::new(ErrorKind::UnsupportedMediaType, "send JSON-RPC as application/json");
        return super::problem_response(&err);
    }
    if body.len() > MAX_BODY_BYTES {
        return Json(error_response(Value::Null, &DevError::new(ErrorKind::TooLarge, "request too large"))).into_response();
    }
    let mut session = Session::new(http.dispatcher.clone(), http.token.clone(), true, None);
    match session.handle_text(&String::from_utf8_lossy(&body)).await {
        Some(reply) => Json(reply).into_response(),
        None => StatusCode::NO_CONTENT.into_response(),
    }
}
