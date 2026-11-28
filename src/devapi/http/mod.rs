//! The HTTP server: REST under `/api/v1`, JSON-RPC at `/rpc`, JSON-RPC over WebSocket at `/ws`,
//! GraphQL at `/graphql` (with `graphql-transport-ws` subscriptions at `/graphql/ws`) and the
//! API explorer page. Every request passes the guard (Host, Origin, token, concurrency).

mod allow;
mod body;
mod explorer;
mod guard;
mod problem;
mod rest;
mod rpc;
mod ws;

pub use body::JsonBody;
pub use explorer::page as explorer_page;
pub use guard::authorized;
pub use problem::{problem_response, ApiError};

use super::dispatch::Dispatcher;
use super::graphql;
use super::limits::MAX_CONCURRENT;
use axum::routing::{get, post};
use axum::Router;
use std::sync::Arc;
use tokio::sync::Semaphore;

/// What every handler shares.
#[derive(Clone)]
pub struct Http {
    pub dispatcher: Arc<Dispatcher>,
    pub token: Arc<str>,
    /// The bound port (for the Host and Origin checks).
    pub port: u16,
    pub schema: async_graphql::dynamic::Schema,
    pub permits: Arc<Semaphore>,
}

impl Http {
    pub fn new(dispatcher: Arc<Dispatcher>, token: Arc<str>, port: u16) -> Self {
        let schema = graphql::schema(dispatcher.clone());
        Self { dispatcher, token, port, schema, permits: Arc::new(Semaphore::new(MAX_CONCURRENT)) }
    }
}

/// The whole HTTP application.
pub fn router(http: Http) -> Router {
    Router::new()
        .nest("/api/v1", rest::routes())
        .route("/rpc", post(rpc::rpc))
        .route("/ws", get(ws::upgrade))
        .route("/graphql", get(graphql::http_get).post(graphql::http_post))
        .route("/graphql/ws", get(graphql::ws_upgrade))
        .route("/graphql/schema.graphql", get(graphql::sdl))
        .route("/explorer", get(explorer::page))
        .route("/", get(rest::root))
        .fallback(problem::not_found)
        .layer(axum::middleware::from_fn_with_state(http.clone(), guard::guard))
        .with_state(http)
}
