//! Streaming JSON-RPC sessions: the TCP port (newline or `Content-Length` framing) and the
//! WebSocket endpoint. Both send the token with `auth` first, then answer calls and collect
//! server notifications (subscribed events).

use simulacra::devapi::client::Result;
use super::websocket::WebSocket;
use serde_json::{json, Value};
use simulacra::devapi::tcp::framing::{encode, next_frame, Framing};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

/// Largest message read.
const MAX_FRAME: usize = 64 * 1024 * 1024;
/// How long a reply may take.
const REPLY_TIMEOUT: Duration = Duration::from_secs(60);

enum Transport {
    Tcp { stream: TcpStream, framing: Framing, buf: Vec<u8> },
    Ws(WebSocket),
}

/// One streaming session.
pub struct Session {
    transport: Transport,
    next_id: u64,
    /// Notifications received while waiting for replies.
    pub notifications: Vec<Value>,
}

impl Session {
    /// A TCP session (`ndjson` framing unless `content_length`), authenticated.
    pub async fn tcp(port: u16, content_length: bool, token: &str) -> Result<Self> {
        let stream = TcpStream::connect(("127.0.0.1", port)).await?;
        let framing = if content_length { Framing::ContentLength } else { Framing::Lines };
        Self::start(Transport::Tcp { stream, framing, buf: Vec::new() }, token).await
    }

    /// A WebSocket session on `authority` (`127.0.0.1:47613`), authenticated with `auth`.
    pub async fn ws(authority: &str, token: &str) -> Result<Self> {
        Self::start(Transport::Ws(WebSocket::connect(authority, "/ws").await?), token).await
    }

    async fn start(transport: Transport, token: &str) -> Result<Self> {
        let mut session = Self { transport, next_id: 0, notifications: Vec::new() };
        session.call("auth", json!({ "token": token })).await?;
        Ok(session)
    }

    /// Calls `method` and waits for its reply (notifications arriving meanwhile are kept).
    pub async fn call(&mut self, method: &str, params: Value) -> Result<Value> {
        self.next_id += 1;
        let id = self.next_id;
        self.send(&simulacra::devapi::client::request(id, method, &params)).await?;
        loop {
            let message = tokio::time::timeout(REPLY_TIMEOUT, self.receive()).await.map_err(|_| format!("{method}: no reply"))??;
            if message.get("id") == Some(&Value::from(id)) {
                return match message.get("error") {
                    Some(error) => Err(format!("{method}: {error}").into()),
                    None => Ok(message["result"].clone()),
                };
            }
            if message.get("method").is_some() {
                self.notifications.push(message);
            }
        }
    }

    /// Waits up to `wait` for a notification matching `wanted`.
    pub async fn notification(&mut self, wait: Duration, wanted: impl Fn(&Value) -> bool) -> Option<Value> {
        if let Some(at) = self.notifications.iter().position(&wanted) {
            return Some(self.notifications.remove(at));
        }
        let deadline = tokio::time::Instant::now() + wait;
        while let Ok(Ok(message)) = tokio::time::timeout_at(deadline, self.receive()).await {
            if wanted(&message) {
                return Some(message);
            }
        }
        None
    }

    async fn send(&mut self, message: &Value) -> Result<()> {
        let text = message.to_string();
        match &mut self.transport {
            Transport::Tcp { stream, framing, .. } => stream.write_all(&encode(*framing, text.as_bytes())).await?,
            Transport::Ws(socket) => socket.send_text(&text).await?,
        }
        Ok(())
    }

    async fn receive(&mut self) -> Result<Value> {
        let text = match &mut self.transport {
            Transport::Ws(socket) => socket.receive_text().await?,
            Transport::Tcp { stream, buf, .. } => loop {
                if let Some((_, body)) = next_frame(buf, MAX_FRAME).map_err(|err| format!("bad frame: {err:?}"))? {
                    break String::from_utf8_lossy(&body).to_string();
                }
                let mut chunk = vec![0u8; 64 * 1024];
                let n = stream.read(&mut chunk).await?;
                if n == 0 {
                    return Err("the connection closed".into());
                }
                buf.extend_from_slice(&chunk[..n]);
            },
        };
        Ok(serde_json::from_str(&text)?)
    }
}
