//! The bridge to the UI thread. `AppState` and the views are main-thread only, so the server's
//! threads send each main-side call as a [`Job`] over a channel to a foreground task of the app,
//! which runs it and replies over a oneshot.

use crate::devapi::capture::Capture;
use crate::devapi::error::{DevError, DevResult, ErrorKind};
use crate::devapi::params::Params;
use crate::devapi::schema::MethodSpec;
use serde_json::Value;
use std::future::Future;
use std::pin::Pin;
use tokio::sync::{mpsc, oneshot};

/// A boxed, sendable future.
pub type BoxFuture<T> = Pin<Box<dyn Future<Output = T> + Send + 'static>>;

/// What a main-side method produced: its result, and a frame to keep as a snapshot.
pub struct Outcome {
    pub value: Value,
    pub capture: Option<Capture>,
}

impl Outcome {
    pub fn value(value: Value) -> Self {
        Self { value, capture: None }
    }
}

/// Runs main-side methods. The app's implementation is [`ChannelExecutor`]; tests use a fake.
pub trait Executor: Send + Sync + 'static {
    fn execute(&self, method: &'static MethodSpec, params: Params) -> BoxFuture<DevResult<Outcome>>;
}

/// One call for the UI thread.
pub struct Job {
    pub method: &'static MethodSpec,
    pub params: Params,
    pub reply: oneshot::Sender<DevResult<Outcome>>,
}

/// Sends jobs to the app's foreground task.
pub struct ChannelExecutor {
    jobs: mpsc::UnboundedSender<Job>,
}

impl ChannelExecutor {
    /// An executor and the receiving end the foreground task drains.
    pub fn new() -> (Self, mpsc::UnboundedReceiver<Job>) {
        let (jobs, receiver) = mpsc::unbounded_channel();
        (Self { jobs }, receiver)
    }
}

impl Executor for ChannelExecutor {
    fn execute(&self, method: &'static MethodSpec, params: Params) -> BoxFuture<DevResult<Outcome>> {
        let (reply, answer) = oneshot::channel();
        let sent = self.jobs.send(Job { method, params, reply });
        Box::pin(async move {
            sent.map_err(|_| DevError::new(ErrorKind::Unavailable, "the app is shutting down"))?;
            answer.await.unwrap_or_else(|_| Err(DevError::new(ErrorKind::Unavailable, "the UI thread dropped the request")))
        })
    }
}
