//! A stand-in AI engine for the shots that need an answer: an OpenAI-compatible chat and
//! embeddings server on `127.0.0.1`, offline and deterministic. Answers are canned sentences
//! stitched from the request's own words (JSON-schema requests get schema-shaped JSON);
//! embeddings are hashed bags of words. A shot asks for it with `"ai": true`.

mod embed;
mod prose;
mod words;

use crate::devapi::client::Result;
use axum::http::{Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::Router;
use prose::{prose, sample, Context};
use serde_json::{json, Value};

/// The port the demo data points its Custom Endpoint at.
pub const PORT: u16 = 8765;
/// Under this path prefix (`/slow/v1/chat/completions`) every answer takes [`SLOW`]: a debate that can be caught while it runs.
const SLOW_PREFIX: &str = "/slow/";
const SLOW: std::time::Duration = std::time::Duration::from_millis(2500);
const BIND_TRIES: u32 = 30;
const BIND_WAIT: std::time::Duration = std::time::Duration::from_millis(100);
const MODEL: &str = "stub-thinker";
const EMBEDDING_MODEL: &str = "stub-embed";

/// The running server; dropping it stops it.
pub struct StandIn(tokio::task::JoinHandle<()>);

impl StandIn {
    /// Starts listening on [`PORT`] (a server stopped a moment ago may still hold it).
    pub async fn start() -> Result<Self> {
        let mut tries = 0;
        let listener = loop {
            match tokio::net::TcpListener::bind(("127.0.0.1", PORT)).await {
                Ok(listener) => break listener,
                Err(_) if tries < BIND_TRIES => tries += 1,
                Err(err) => return Err(format!("the stand-in AI cannot listen on 127.0.0.1:{PORT}: {err}").into()),
            }
            tokio::time::sleep(BIND_WAIT).await;
        };
        let app = Router::new().fallback(serve);
        Ok(Self(tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        })))
    }
}

impl Drop for StandIn {
    fn drop(&mut self) {
        self.0.abort();
    }
}

async fn serve(method: Method, uri: Uri, body: String) -> Response {
    let body = serde_json::from_str(&body).unwrap_or(Value::Null);
    if uri.path().starts_with(SLOW_PREFIX) {
        tokio::time::sleep(SLOW).await;
    }
    match answer(method.as_str(), uri.path(), &body) {
        Some(reply) => axum::Json(reply).into_response(),
        None => (StatusCode::NOT_FOUND, axum::Json(json!({ "error": { "message": format!("stand-in AI: no route for {method} {uri}") } }))).into_response(),
    }
}

/// The reply to a request, if the stand-in knows its route.
pub fn answer(method: &str, path: &str, body: &Value) -> Option<Value> {
    if method == "GET" && path.ends_with("/models") {
        return Some(json!({ "object": "list", "data": [{ "id": MODEL, "object": "model" }] }));
    }
    if path.ends_with("/embeddings") {
        return Some(embeddings(body));
    }
    path.ends_with("/chat/completions").then(|| chat(body))
}

fn embeddings(body: &Value) -> Value {
    let inputs = match &body["input"] {
        Value::Array(items) => items.iter().map(|item| item.as_str().unwrap_or_default().to_string()).collect(),
        Value::String(text) => vec![text.clone()],
        _ => vec![String::new()],
    };
    let data: Vec<Value> = inputs.iter().enumerate().map(|(index, text)| json!({ "object": "embedding", "index": index, "embedding": embed::embed(text) })).collect();
    json!({ "object": "list", "model": body["model"].as_str().unwrap_or(EMBEDDING_MODEL), "data": data, "usage": { "prompt_tokens": 0, "total_tokens": 0 } })
}

fn chat(body: &Value) -> Value {
    let messages = body["messages"].as_array().map_or(&[][..], Vec::as_slice);
    let ctx = Context::of(messages);
    let schema = &body["response_format"]["json_schema"]["schema"];
    let content = if schema.is_object() { sample(schema, &ctx, "", 0).to_string() } else { prose(&ctx, 3) };
    let tokens = content.len() / 4;
    json!({
        "id": format!("stub-{:08x}", ctx.seed), "object": "chat.completion", "model": body["model"].as_str().unwrap_or(MODEL),
        "choices": [{ "index": 0, "finish_reason": "stop", "message": { "role": "assistant", "content": content } }],
        "usage": { "prompt_tokens": body.to_string().len() / 4, "completion_tokens": tokens, "total_tokens": 0 },
    })
}

#[cfg(test)]
mod tests;
