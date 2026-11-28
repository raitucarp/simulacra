//! JSON-RPC 2.0 messages: reading one request object and writing responses and notifications.

use crate::devapi::error::{DevError, DevResult, ErrorKind};
use serde_json::{json, Value};

/// The protocol version every message carries.
pub const VERSION: &str = "2.0";
/// The notification method of subscribed events.
pub const EVENT_NOTIFICATION: &str = "events.event";

/// One request (a notification has no `id`).
#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub id: Option<Value>,
    pub method: String,
    pub params: Value,
}

impl Request {
    /// Reads a request object; the error (boxed: it is large) carries the id to answer with (`null` when unknown).
    pub fn read(value: Value) -> Result<Self, Box<(Value, DevError)>> {
        let invalid = |id: Value, why: &str| Box::new((id, DevError::new(ErrorKind::InvalidRequest, why.to_string())));
        let Value::Object(mut object) = value else {
            return Err(invalid(Value::Null, "a request must be an object"));
        };
        let id = match object.remove("id") {
            None => None,
            Some(id @ (Value::String(_) | Value::Number(_) | Value::Null)) => Some(id),
            Some(_) => return Err(invalid(Value::Null, "`id` must be a string, a number or null")),
        };
        let answer_to = id.clone().unwrap_or(Value::Null);
        if object.get("jsonrpc").and_then(Value::as_str) != Some(VERSION) {
            return Err(invalid(answer_to, "`jsonrpc` must be \"2.0\""));
        }
        let Some(Value::String(method)) = object.remove("method") else {
            return Err(invalid(answer_to, "`method` must be a string"));
        };
        let params = match object.remove("params") {
            None => Value::Null,
            Some(params @ (Value::Object(_) | Value::Array(_))) => params,
            Some(_) => return Err(invalid(answer_to, "`params` must be an object or an array")),
        };
        Ok(Self { id, method, params })
    }
}

/// The response to request `id`.
pub fn response(id: Value, result: DevResult<Value>) -> Value {
    match result {
        Ok(result) => json!({ "jsonrpc": VERSION, "id": id, "result": result }),
        Err(err) => error_response(id, &err),
    }
}

/// An error response.
pub fn error_response(id: Value, err: &DevError) -> Value {
    json!({ "jsonrpc": VERSION, "id": id, "error": err.to_rpc() })
}

/// A server notification.
pub fn notification(method: &str, params: Value) -> Value {
    json!({ "jsonrpc": VERSION, "method": method, "params": params })
}
