//! The JSON request body of REST, JSON-RPC and GraphQL requests: `application/json` (or any
//! `+json` type such as `application/merge-patch+json`), within the size limit. An empty body
//! reads as `null`.

use super::problem::ApiError;
use crate::devapi::error::{DevError, ErrorKind};
use crate::devapi::limits::MAX_BODY_BYTES;
use axum::extract::{FromRequest, Request};
use axum::http::header;
use serde_json::Value;

/// A parsed JSON body.
pub struct JsonBody(pub Value);

/// Whether a `Content-Type` value is JSON.
pub fn is_json(content_type: &str) -> bool {
    let essence = content_type.split(';').next().unwrap_or_default().trim().to_ascii_lowercase();
    essence == "application/json" || (essence.starts_with("application/") && essence.ends_with("+json"))
}

impl<S: Send + Sync> FromRequest<S> for JsonBody {
    type Rejection = ApiError;

    async fn from_request(request: Request, _: &S) -> Result<Self, Self::Rejection> {
        let content_type = request.headers().get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or_default().to_string();
        let bytes = axum::body::to_bytes(request.into_body(), MAX_BODY_BYTES)
            .await
            .map_err(|_| DevError::new(ErrorKind::TooLarge, format!("bodies are limited to {MAX_BODY_BYTES} bytes")))?;
        if bytes.iter().all(u8::is_ascii_whitespace) {
            return Ok(Self(Value::Null));
        }
        if !is_json(&content_type) {
            return Err(DevError::new(ErrorKind::UnsupportedMediaType, "send the body as application/json").into());
        }
        serde_json::from_slice(&bytes).map(Self).map_err(|err| DevError::new(ErrorKind::Parse, err.to_string()).into())
    }
}
