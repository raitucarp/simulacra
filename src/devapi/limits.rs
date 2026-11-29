//! Request limits shared by the transports.

/// Largest HTTP request body (an expected UI dump for `ui.diff` can be large).
pub const MAX_BODY_BYTES: usize = 8 * 1024 * 1024;
/// Largest JSON-RPC message on the TCP port or a WebSocket.
pub const MAX_FRAME_BYTES: usize = 8 * 1024 * 1024;
/// HTTP requests served at once (the rest wait their turn).
pub const MAX_CONCURRENT: usize = 16;
/// Requests in one JSON-RPC batch.
pub const MAX_BATCH: usize = 64;
/// Failed `auth` attempts before a TCP or WebSocket session is closed.
pub const MAX_AUTH_FAILURES: u32 = 3;
/// TCP connections served at once.
pub const MAX_TCP_CONNECTIONS: usize = 16;
