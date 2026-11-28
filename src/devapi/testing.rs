//! A fake UI thread for tests: main-side calls echo their method and parameters (snapshots
//! capture a tiny frame, `posts.get` of `missing` is not found), so every façade can be driven
//! without a gpui window.

use super::capture::{Capture, PixelRect};
use super::dispatch::{BoxFuture, Dispatcher, Executor, Outcome, ServerInfo};
use super::error::{DevError, DevResult};
use super::http::{router, Http};
use super::params::Params;
use super::schema::MethodSpec;
use axum::Router;
use serde_json::{json, Value};
use std::sync::Arc;
use std::time::Instant;

/// The token the test server expects.
pub const TOKEN: &str = "test-token-0123456789abcdef";
/// The port the test server pretends to listen on.
pub const PORT: u16 = 47613;

/// Echoes main-side calls.
pub struct FakeExecutor;

impl Executor for FakeExecutor {
    fn execute(&self, method: &'static MethodSpec, params: Params) -> BoxFuture<DevResult<Outcome>> {
        Box::pin(async move { fake(method.name, params) })
    }
}

fn fake(name: &str, params: Params) -> DevResult<Outcome> {
    if name.starts_with("snapshot.") {
        let mut image = image::RgbaImage::new(8, 6);
        image.put_pixel(2, 2, image::Rgba([10, 20, 30, 255]));
        let crop = (name == "snapshot.element").then_some(PixelRect { x: 1, y: 1, width: 4, height: 3 });
        return Ok(Outcome { value: Value::Null, capture: Some(Capture { image, crop, meta: json!({ "target": name, "scaleFactor": 1.0 }) }) });
    }
    if name == "posts.get" && params.str("id") == Some("missing") {
        return Err(DevError::not_found("no such post"));
    }
    Ok(Outcome::value(json!({ "method": name, "params": Value::Object(params.0) })))
}

/// A dispatcher over the fake executor.
pub fn dispatcher() -> Arc<Dispatcher> {
    Arc::new(Dispatcher::new(Arc::new(FakeExecutor), ServerInfo { http_port: PORT, tcp_port: Some(PORT + 1), started: Instant::now() }))
}

/// The HTTP application over the fake executor.
pub fn app() -> Router {
    router(Http::new(dispatcher(), Arc::from(TOKEN), PORT))
}

/// A request with the right Host and token.
pub fn request(method: &str, uri: &str, body: Option<Value>) -> axum::http::Request<axum::body::Body> {
    let builder = axum::http::Request::builder()
        .method(method)
        .uri(uri)
        .header("host", format!("127.0.0.1:{PORT}"))
        .header("authorization", format!("Bearer {TOKEN}"));
    match body {
        Some(body) => builder.header("content-type", "application/json").body(axum::body::Body::from(body.to_string())),
        None => builder.body(axum::body::Body::empty()),
    }
    .expect("a valid request")
}

/// Sends `request` to `app` and returns the status, headers and body.
pub async fn send(app: Router, request: axum::http::Request<axum::body::Body>) -> (u16, axum::http::HeaderMap, Vec<u8>) {
    use tower::ServiceExt;
    let response = app.oneshot(request).await.expect("the router answers");
    let status = response.status().as_u16();
    let headers = response.headers().clone();
    let body = axum::body::to_bytes(response.into_body(), usize::MAX).await.expect("a body");
    (status, headers, body.to_vec())
}

/// The JSON of a body.
pub fn json_of(body: &[u8]) -> Value {
    serde_json::from_slice(body).unwrap_or(Value::Null)
}
