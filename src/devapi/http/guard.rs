//! The guard in front of every route:
//!
//! - **Host**: only `127.0.0.1:<port>` and `localhost:<port>` (stops DNS rebinding);
//! - **Origin**: a browser origin other than this server's own (the explorer page) is refused,
//!   so web pages cannot drive the app (CSRF);
//! - **token**: `Authorization: Bearer <token>`, except for the explorer page itself (it holds
//!   no data) and WebSocket upgrades, which authenticate inside their protocol;
//! - **concurrency**: at most `MAX_CONCURRENT` requests at once;
//! - empty 404 / 405 responses become problem documents, and `OPTIONS` answers with `Allow`.

use super::allow::allowed;
use super::problem::problem_response;
use super::Http;
use crate::devapi::error::{DevError, ErrorKind};
use crate::devapi::token;
use axum::extract::{Request, State};
use axum::http::{header, HeaderMap, HeaderValue, Method, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

pub async fn guard(State(http): State<Http>, request: Request, next: Next) -> Response {
    if let Err(err) = check(&http, &request) {
        return problem_response(&err);
    }
    let Ok(_permit) = http.permits.clone().acquire_owned().await else {
        return problem_response(&DevError::new(ErrorKind::Unavailable, "the server is stopping"));
    };
    let path = request.uri().path().to_string();
    let mut response = if request.method() == Method::OPTIONS { options(&path) } else { finish(next.run(request).await, &path) };
    response.headers_mut().entry(header::CACHE_CONTROL).or_insert(HeaderValue::from_static("no-store"));
    response
}

/// `OPTIONS`: `204` with the verbs of `path` in `Allow`, or `404` for an unknown path.
fn options(path: &str) -> Response {
    let verbs = allowed(path);
    if verbs.is_empty() {
        return problem_response(&DevError::not_found("no such resource; GET /api/v1 lists them"));
    }
    let mut reply = StatusCode::NO_CONTENT.into_response();
    if let Ok(allow) = HeaderValue::from_str(&format!("{}, OPTIONS", verbs.join(", "))) {
        reply.headers_mut().insert(header::ALLOW, allow);
    }
    reply
}

/// The Host, Origin and token checks.
pub fn check(http: &Http, request: &Request) -> Result<(), DevError> {
    let headers = request.headers();
    let allowed = [format!("127.0.0.1:{}", http.port), format!("localhost:{}", http.port)];
    let host = headers.get(header::HOST).and_then(|v| v.to_str().ok()).unwrap_or_default();
    if !allowed.iter().any(|ok| ok.eq_ignore_ascii_case(host)) {
        return Err(DevError::new(ErrorKind::Forbidden, format!("Host `{host}` is not this server (use 127.0.0.1:{})", http.port)));
    }
    if let Some(origin) = headers.get(header::ORIGIN) {
        let origin = origin.to_str().unwrap_or("?");
        if !allowed.iter().any(|ok| origin.eq_ignore_ascii_case(&format!("http://{ok}"))) {
            return Err(DevError::new(ErrorKind::Forbidden, format!("requests from the browser origin `{origin}` are refused")));
        }
    }
    if is_public(request) || is_socket(request) || authorized(headers, &http.token) {
        return Ok(());
    }
    Err(DevError::new(ErrorKind::Unauthorized, "send `Authorization: Bearer <token>` (the token is in Settings › Advanced and in dev-api.json)"))
}

/// Whether the headers carry the right bearer token.
pub fn authorized(headers: &HeaderMap, expected: &str) -> bool {
    let given = headers.get(header::AUTHORIZATION).and_then(|v| v.to_str().ok()).and_then(token::from_bearer);
    given.is_some_and(|given| token::matches(expected, given))
}

/// The explorer page (static HTML; it asks for the token itself).
fn is_public(request: &Request) -> bool {
    let path = request.uri().path();
    let html = request.headers().get(header::ACCEPT).and_then(|v| v.to_str().ok()).is_some_and(|accept| accept.contains("text/html"));
    request.method() == Method::GET && (path == "/explorer" || (path == "/graphql" && html && request.uri().query().is_none()))
}

/// A WebSocket upgrade of `/ws` or `/graphql/ws` (they check the token in their protocol).
fn is_socket(request: &Request) -> bool {
    let upgrade = request.headers().get(header::UPGRADE).and_then(|v| v.to_str().ok()).is_some_and(|v| v.eq_ignore_ascii_case("websocket"));
    upgrade && request.method() == Method::GET && matches!(request.uri().path(), "/ws" | "/graphql/ws")
}

/// Empty 404 / 405 responses → problem documents (a 405 lists the verbs in `Allow`).
fn finish(response: Response, path: &str) -> Response {
    let status = response.status();
    let header_allow = response.headers().get(header::ALLOW).and_then(|v| v.to_str().ok()).map(str::to_string);
    let allow = header_allow.or_else(|| (status == StatusCode::METHOD_NOT_ALLOWED).then(|| allowed(path).join(", ")));
    if response.headers().contains_key(header::CONTENT_TYPE) {
        return response;
    }
    let err = match status {
        StatusCode::NOT_FOUND => DevError::not_found("no such resource; GET /api/v1 lists them"),
        StatusCode::METHOD_NOT_ALLOWED => DevError::new(ErrorKind::MethodNotAllowed, format!("use {}", allow.clone().unwrap_or_default())),
        _ => return response,
    };
    let mut reply = problem_response(&err);
    if let Some(allow) = allow.and_then(|allow| HeaderValue::from_str(&allow).ok()) {
        reply.headers_mut().insert(header::ALLOW, allow);
    }
    reply
}
