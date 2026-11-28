//! One error type for every façade: each kind has its JSON-RPC code, HTTP status and RFC 9457
//! problem type, so a failure reads the same over REST, GraphQL, JSON-RPC, WebSocket and TCP.

use serde_json::{json, Value};

/// What went wrong.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    /// The request was not valid JSON.
    Parse,
    /// Valid JSON, but not a valid request.
    InvalidRequest,
    MethodNotFound,
    /// The resource exists but not with this HTTP verb.
    MethodNotAllowed,
    InvalidParams,
    Internal,
    /// No or a wrong token.
    Unauthorized,
    /// A browser origin or a foreign Host header.
    Forbidden,
    /// No such window, element, snapshot, post, command…
    NotFound,
    /// The target matched several elements.
    Ambiguous,
    /// The request body is not JSON.
    UnsupportedMediaType,
    /// The request body is too large.
    TooLarge,
    /// This platform or build cannot do it (snapshots on Linux).
    Unsupported,
    /// Planned but not implemented yet.
    NotImplemented,
    /// The UI is not ready (no main window yet) or is shutting down.
    Unavailable,
    Timeout,
}

impl ErrorKind {
    /// `(JSON-RPC code, HTTP status, problem slug, title)`.
    const fn facts(self) -> (i64, u16, &'static str, &'static str) {
        match self {
            Self::Parse => (-32700, 400, "parse-error", "Parse error"),
            Self::InvalidRequest => (-32600, 400, "invalid-request", "Invalid request"),
            Self::MethodNotFound => (-32601, 404, "method-not-found", "Method not found"),
            Self::MethodNotAllowed => (-32005, 405, "method-not-allowed", "Method not allowed"),
            Self::InvalidParams => (-32602, 422, "invalid-params", "Invalid parameters"),
            Self::Internal => (-32603, 500, "internal-error", "Internal error"),
            Self::Unauthorized => (-32001, 401, "unauthorized", "Unauthorized"),
            Self::Forbidden => (-32002, 403, "forbidden", "Forbidden"),
            Self::NotFound => (-32004, 404, "not-found", "Not found"),
            Self::Ambiguous => (-32009, 409, "ambiguous-target", "Ambiguous target"),
            Self::UnsupportedMediaType => (-32015, 415, "unsupported-media-type", "Unsupported media type"),
            Self::TooLarge => (-32013, 413, "payload-too-large", "Payload too large"),
            Self::Unsupported => (-32010, 501, "unsupported", "Not supported here"),
            Self::NotImplemented => (-32011, 501, "not-implemented", "Not implemented yet"),
            Self::Unavailable => (-32003, 503, "unavailable", "Unavailable"),
            Self::Timeout => (-32008, 504, "timeout", "Timed out"),
        }
    }

    pub const fn rpc_code(self) -> i64 {
        self.facts().0
    }

    pub const fn http_status(self) -> u16 {
        self.facts().1
    }

    pub const fn slug(self) -> &'static str {
        self.facts().2
    }

    pub const fn title(self) -> &'static str {
        self.facts().3
    }
}

/// Problem type URIs: `urn:simulacra:dev-api:<slug>`.
pub const PROBLEM_URN: &str = "urn:simulacra:dev-api:";

/// A failed call.
#[derive(Debug, Clone, PartialEq)]
pub struct DevError {
    pub kind: ErrorKind,
    pub message: String,
    pub data: Option<Value>,
}

impl DevError {
    pub fn new(kind: ErrorKind, message: impl Into<String>) -> Self {
        Self { kind, message: message.into(), data: None }
    }

    pub fn with_data(mut self, data: Value) -> Self {
        self.data = Some(data);
        self
    }

    pub fn invalid_params(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::InvalidParams, message)
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::NotFound, message)
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::Internal, message)
    }

    /// The JSON-RPC `error` object.
    pub fn to_rpc(&self) -> Value {
        let mut error = json!({ "code": self.kind.rpc_code(), "message": self.message });
        if let Some(data) = &self.data {
            error["data"] = data.clone();
        }
        error
    }

    /// The RFC 9457 problem document.
    pub fn to_problem(&self) -> Value {
        let mut problem = json!({
            "type": format!("{PROBLEM_URN}{}", self.kind.slug()),
            "title": self.kind.title(),
            "status": self.kind.http_status(),
            "detail": self.message,
            "code": self.kind.rpc_code(),
        });
        if let Some(data) = &self.data {
            problem["data"] = data.clone();
        }
        problem
    }
}

impl std::fmt::Display for DevError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.kind.title(), self.message)
    }
}

impl std::error::Error for DevError {}

/// Shorthand for results of the developer API.
pub type DevResult<T> = Result<T, DevError>;
