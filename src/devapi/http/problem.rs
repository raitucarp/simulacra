//! RFC 9457 problem responses (`application/problem+json`).

use crate::devapi::error::{DevError, ErrorKind};
use axum::http::{header, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};

/// The media type of problem documents.
pub const PROBLEM_JSON: &str = "application/problem+json";

/// A failed REST call, rendered as a problem document.
#[derive(Debug)]
pub struct ApiError(pub DevError);

impl From<DevError> for ApiError {
    fn from(err: DevError) -> Self {
        Self(err)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        problem_response(&self.0)
    }
}

/// The problem response of `err`.
pub fn problem_response(err: &DevError) -> Response {
    let status = StatusCode::from_u16(err.kind.http_status()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    let mut response = (status, err.to_problem().to_string()).into_response();
    response.headers_mut().insert(header::CONTENT_TYPE, HeaderValue::from_static(PROBLEM_JSON));
    if err.kind == ErrorKind::Unauthorized {
        response.headers_mut().insert(header::WWW_AUTHENTICATE, HeaderValue::from_static("Bearer realm=\"simulacra-dev-api\""));
    }
    response
}

/// The fallback of unknown paths.
pub async fn not_found() -> Response {
    problem_response(&DevError::not_found("no such resource; GET /api/v1 lists them"))
}
