//! JSON-RPC 2.0 sessions: single requests, batches and notifications, the `auth` handshake of
//! streaming transports and their event subscriptions. HTTP (`/rpc`), WebSocket (`/ws`) and the
//! TCP port all run their messages through a [`Session`].

mod message;
mod subscriptions;

pub use message::{error_response, notification, response, Request, EVENT_NOTIFICATION, VERSION};

use super::dispatch::Dispatcher;
use super::error::{DevError, DevResult, ErrorKind};
use super::limits::{MAX_AUTH_FAILURES, MAX_BATCH};
use super::token;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::mpsc;

/// One client's conversation.
pub struct Session {
    dispatcher: Arc<Dispatcher>,
    token: Arc<str>,
    authenticated: bool,
    auth_failures: u32,
    /// Where notifications go (streaming transports only).
    notify: Option<mpsc::UnboundedSender<Value>>,
    subscriptions: HashMap<String, tokio::task::JoinHandle<()>>,
    next_subscription: u64,
}

impl Session {
    /// A session whose transport already checked the token (HTTP, or a WebSocket that sent it).
    /// `notify` is where its notifications go (`None` over plain HTTP).
    pub fn new(dispatcher: Arc<Dispatcher>, token: Arc<str>, authenticated: bool, notify: Option<mpsc::UnboundedSender<Value>>) -> Self {
        Self { dispatcher, token, authenticated, auth_failures: 0, notify, subscriptions: HashMap::new(), next_subscription: 0 }
    }

    /// Whether the client failed `auth` too often and the connection should close.
    pub fn should_close(&self) -> bool {
        self.auth_failures >= MAX_AUTH_FAILURES
    }

    /// Handles one message (a request or a batch); `None` when nothing is to be sent back
    /// (only notifications).
    pub async fn handle_text(&mut self, text: &str) -> Option<Value> {
        match serde_json::from_str::<Value>(text) {
            Ok(value) => self.handle_value(value).await,
            Err(err) => Some(error_response(Value::Null, &DevError::new(ErrorKind::Parse, err.to_string()))),
        }
    }

    pub async fn handle_value(&mut self, value: Value) -> Option<Value> {
        let Value::Array(items) = value else {
            return self.handle_one(value).await;
        };
        if items.is_empty() || items.len() > MAX_BATCH {
            let why = format!("a batch holds 1 to {MAX_BATCH} requests");
            return Some(error_response(Value::Null, &DevError::new(ErrorKind::InvalidRequest, why)));
        }
        let mut answers = Vec::new();
        for item in items {
            answers.extend(self.handle_one(item).await);
        }
        (!answers.is_empty()).then_some(Value::Array(answers))
    }

    async fn handle_one(&mut self, value: Value) -> Option<Value> {
        let request = match Request::read(value) {
            Ok(request) => request,
            Err(failure) => return Some(error_response(failure.0, &failure.1)),
        };
        let result = self.run(&request.method, request.params).await;
        request.id.map(|id| response(id, result))
    }

    async fn run(&mut self, method: &str, params: Value) -> DevResult<Value> {
        if method == "auth" {
            return self.auth(&params);
        }
        if !self.authenticated {
            return Err(DevError::new(ErrorKind::Unauthorized, "call `auth` with the token first"));
        }
        match method {
            "events.subscribe" if self.notify.is_some() => self.subscribe(params),
            "events.unsubscribe" if self.notify.is_some() => self.unsubscribe(params),
            _ => self.dispatcher.call(method, params).await,
        }
    }

    /// `auth {token}` (or `auth [token]`).
    fn auth(&mut self, params: &Value) -> DevResult<Value> {
        let given = params.get("token").or_else(|| params.get(0)).and_then(Value::as_str).unwrap_or_default();
        if token::matches(&self.token, given) {
            self.authenticated = true;
            return Ok(json!({ "ok": true, "message": "authenticated" }));
        }
        self.auth_failures += 1;
        Err(DevError::new(ErrorKind::Unauthorized, "wrong token"))
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        for (_, task) in self.subscriptions.drain() {
            task.abort();
        }
    }
}

#[cfg(test)]
mod tests;
