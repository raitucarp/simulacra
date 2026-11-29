//! `GET /events`: Server-Sent Events (`Accept: text/event-stream`, optionally `?kinds=a,b`) or
//! the most recent events as JSON (`?limit=`).

use super::{call, ok, typed_query};
use crate::devapi::events::{bus, wanted};
use crate::devapi::http::{ApiError, Http};
use axum::extract::{Query, State};
use axum::http::{header, HeaderMap};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use futures_util::stream;
use std::collections::HashMap;
use std::convert::Infallible;
use tokio::sync::broadcast::error::RecvError;

pub(super) fn routes() -> Router<Http> {
    Router::new().route("/events", get(events))
}

async fn events(State(http): State<Http>, headers: HeaderMap, Query(query): Query<HashMap<String, String>>) -> Result<Response, ApiError> {
    let streaming = headers.get(header::ACCEPT).and_then(|v| v.to_str().ok()).is_some_and(|accept| accept.contains("text/event-stream"));
    if !streaming {
        let params = typed_query("events.recent", &query)?;
        return Ok(ok(call(&http, "events.recent", params).await?));
    }
    let params = typed_query("events.subscribe", &query)?;
    let kinds: Vec<String> = params.get("kinds").and_then(|k| serde_json::from_value(k.clone()).ok()).unwrap_or_default();
    let receiver = bus().subscribe();
    let events = stream::unfold((receiver, kinds), |(mut receiver, kinds)| async move {
        loop {
            match receiver.recv().await {
                Ok(event) if wanted(&event, &kinds) => {
                    let kind = event.get("kind").and_then(|k| k.as_str()).unwrap_or("event").to_string();
                    let seq = event.get("seq").map(ToString::to_string).unwrap_or_default();
                    let sse = Event::default().event(kind).id(seq).data(event.to_string());
                    return Some((Ok::<_, Infallible>(sse), (receiver, kinds)));
                }
                Ok(_) | Err(RecvError::Lagged(_)) => {}
                Err(RecvError::Closed) => return None,
            }
        }
    });
    Ok(Sse::new(events).keep_alive(KeepAlive::default()).into_response())
}
