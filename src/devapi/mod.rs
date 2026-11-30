//! The developer-mode API (feature `dev-api`, on by default; off at run time until Settings ›
//! Advanced › Developer mode and its API switch, or `SIMULACRA_DEV_API=1`, turn it on).
//!
//! It captures PNG snapshots of windows and single elements, exposes the registered UI tree for
//! expected-versus-actual comparisons and drives the UI, so documentation screenshots and UI
//! tests need no operating-system window scripting. One method catalogue ([`catalogue`]) is
//! served identically by every façade through one dispatcher ([`dispatch`]):
//!
//! - REST under `/api/v1` ([`http::rest`](http)), RFC 9457 errors, OpenAPI 3.1 at
//!   `/api/v1/openapi.json`;
//! - GraphQL at `/graphql` with `graphql-transport-ws` subscriptions at `/graphql/ws`
//!   ([`graphql`]), and a self-contained explorer page at `/explorer`;
//! - JSON-RPC 2.0 over HTTP (`/rpc`), WebSocket (`/ws`) and raw TCP ([`tcp`], newline or
//!   `Content-Length` framing), with `rpc.discover` returning an OpenRPC document ([`docs`]).
//!
//! Security ([`http`] guard, [`token`]): it binds `127.0.0.1` only, needs a 256-bit bearer token
//! on every transport, checks the `Host` header (DNS rebinding) and refuses browser origins other
//! than its own explorer (CSRF), and limits body size and concurrency. A discovery file
//! (`<data dir>/dev-api.json`, owner-only) tells automation where it listens.
//!
//! The app's state is main-thread only, so the server's threads send main-side calls to a
//! foreground task ([`host`]) that runs them against the main window and replies.

pub mod config;
pub mod hooks;
pub mod token;

#[cfg(feature = "dev-api")]
pub mod capture;
#[cfg(feature = "dev-api")]
pub mod catalogue;
#[cfg(all(feature = "dev-api", feature = "codegen"))]
pub mod client;
#[cfg(feature = "dev-api")]
pub mod dispatch;
#[cfg(feature = "dev-api")]
pub mod docs;
#[cfg(feature = "dev-api")]
pub mod error;
#[cfg(feature = "dev-api")]
pub mod events;
#[cfg(feature = "dev-api")]
pub mod fixtures;
#[cfg(feature = "dev-api")]
pub mod graphql;
#[cfg(feature = "dev-api")]
pub mod host;
#[cfg(feature = "dev-api")]
pub mod http;
#[cfg(feature = "dev-api")]
pub mod limits;
#[cfg(feature = "dev-api")]
pub mod merge;
#[cfg(feature = "dev-api")]
pub mod params;
#[cfg(feature = "dev-api")]
pub mod rpc;
#[cfg(feature = "dev-api")]
pub mod schema;
#[cfg(feature = "dev-api")]
pub mod server;
#[cfg(feature = "dev-api")]
pub mod store;
#[cfg(feature = "dev-api")]
pub mod tcp;
#[cfg(feature = "dev-api")]
pub mod uitree;

#[cfg(all(test, feature = "dev-api"))]
mod testing;
#[cfg(all(test, feature = "dev-api"))]
mod tests;

/// Whether this build contains the developer API.
pub const AVAILABLE: bool = cfg!(feature = "dev-api");
