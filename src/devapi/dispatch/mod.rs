//! The one command layer behind every façade: a call is looked up in the catalogue, its
//! parameters are checked, then it runs on the server (documents, snapshots, events) or is sent
//! to the UI thread. Captured frames are encoded off both threads and kept in the store.

mod executor;
mod server_side;
mod snapshots;

pub use executor::{BoxFuture, ChannelExecutor, Executor, Job, Outcome};

use super::catalogue;
use super::error::{DevError, DevResult, ErrorKind};
use super::params::Params;
use super::schema::{MethodSpec, Side};
use super::store::SnapshotStore;
use serde_json::Value;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// How long a UI-thread call may take beyond its own `timeoutMs`.
const MAIN_THREAD_GRACE: Duration = Duration::from_secs(15);
/// The longest wait a caller may ask for.
const MAX_TIMEOUT_MS: u64 = 120_000;

/// Facts about the running server that methods report.
#[derive(Debug, Clone)]
pub struct ServerInfo {
    pub http_port: u16,
    pub tcp_port: Option<u16>,
    pub started: Instant,
}

/// The dispatcher every transport shares.
pub struct Dispatcher {
    exec: Arc<dyn Executor>,
    pub snapshots: SnapshotStore,
    pub info: ServerInfo,
}

impl Dispatcher {
    pub fn new(exec: Arc<dyn Executor>, info: ServerInfo) -> Self {
        Self { exec, snapshots: SnapshotStore::default(), info }
    }

    /// Calls `name` with `params` (an object, a positional array or null).
    pub async fn call(&self, name: &str, params: Value) -> DevResult<Value> {
        let spec = catalogue::method(name).ok_or_else(|| DevError::new(ErrorKind::MethodNotFound, format!("no method `{name}`")))?;
        let params = Params::parse(spec, params)?;
        self.call_checked(spec, params).await
    }

    /// Calls a method whose parameters are already checked.
    pub async fn call_checked(&self, spec: &'static MethodSpec, params: Params) -> DevResult<Value> {
        match spec.side {
            Side::Server => self.server_side(spec, &params),
            Side::Main => self.main_side(spec, params).await,
        }
    }

    async fn main_side(&self, spec: &'static MethodSpec, params: Params) -> DevResult<Value> {
        let inline = params.bool("inline").unwrap_or(false);
        let window = params.window().to_string();
        let own = params.i64("timeoutMs").map_or(Duration::ZERO, |ms| Duration::from_millis((ms.max(0) as u64).min(MAX_TIMEOUT_MS)));
        let outcome = tokio::time::timeout(own + MAIN_THREAD_GRACE, self.exec.execute(spec, params))
            .await
            .map_err(|_| DevError::new(ErrorKind::Timeout, format!("{} did not finish on the UI thread", spec.name)))??;
        match outcome.capture {
            Some(capture) => self.keep(capture, &window, inline).await,
            None => Ok(outcome.value),
        }
    }
}

/// The REST location of snapshot `id`.
pub fn snapshot_url(id: &str) -> String {
    format!("/api/v1/snapshots/{id}")
}
