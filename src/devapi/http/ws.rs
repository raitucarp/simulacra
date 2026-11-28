//! JSON-RPC 2.0 over WebSocket (`/ws`): text messages carry requests and batches; server
//! notifications (subscribed events) arrive in between. A client without an `Authorization`
//! header must `auth` first.

use super::guard::authorized;
use super::Http;
use crate::devapi::limits::MAX_FRAME_BYTES;
use crate::devapi::rpc::Session;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;
use serde_json::Value;
use tokio::sync::mpsc;

pub async fn upgrade(State(http): State<Http>, headers: HeaderMap, upgrade: WebSocketUpgrade) -> Response {
    let authenticated = authorized(&headers, &http.token);
    upgrade.max_message_size(MAX_FRAME_BYTES).on_upgrade(move |socket| serve(socket, http, authenticated))
}

async fn serve(mut socket: WebSocket, http: Http, authenticated: bool) {
    let (notify, mut notifications) = mpsc::unbounded_channel::<Value>();
    let mut session = Session::new(http.dispatcher.clone(), http.token.clone(), authenticated, Some(notify));
    loop {
        tokio::select! {
            incoming = socket.recv() => {
                let text = match incoming {
                    Some(Ok(Message::Text(text))) => text.to_string(),
                    Some(Ok(Message::Binary(bytes))) => String::from_utf8_lossy(&bytes).to_string(),
                    Some(Ok(Message::Ping(_) | Message::Pong(_))) => continue,
                    Some(Ok(Message::Close(_)) | Err(_)) | None => break,
                };
                if let Some(reply) = session.handle_text(&text).await {
                    if socket.send(Message::Text(reply.to_string().into())).await.is_err() {
                        break;
                    }
                }
                if session.should_close() {
                    break;
                }
            }
            Some(note) = notifications.recv() => {
                if socket.send(Message::Text(note.to_string().into())).await.is_err() {
                    break;
                }
            }
        }
    }
}
