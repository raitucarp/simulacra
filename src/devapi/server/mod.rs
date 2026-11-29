//! The server's lifecycle: listeners bound on `127.0.0.1` (synchronously, so a busy port is
//! reported at once), a dedicated thread with a small multi-thread tokio runtime serving HTTP and
//! TCP, the discovery file, and a prompt stop.

pub mod discovery;

use super::config::ServerConfig;
use super::dispatch::{Dispatcher, Executor, ServerInfo};
use super::events;
use super::http::{router, Http};
use std::net::{Ipv4Addr, TcpListener};
use std::path::PathBuf;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use tokio::sync::watch;

/// How long open requests may finish once a stop is asked for.
const GRACE: Duration = Duration::from_millis(300);
/// Worker threads of the server's runtime.
const WORKERS: usize = 2;

/// A running server; dropping it stops it.
pub struct RunningServer {
    pub http_port: u16,
    pub tcp_port: Option<u16>,
    pub token: Arc<str>,
    stop: watch::Sender<bool>,
    thread: Option<JoinHandle<()>>,
    discovery: Option<PathBuf>,
}

impl RunningServer {
    /// Binds the listeners and starts serving; main-side calls go to `exec`.
    pub fn start(config: &ServerConfig, exec: Arc<dyn Executor>) -> std::io::Result<Self> {
        let http = bind(config.http_port)?;
        let tcp = config.tcp_port.map(bind).transpose()?;
        let http_port = http.local_addr()?.port();
        let tcp_port = tcp.as_ref().map(|tcp| tcp.local_addr().map(|addr| addr.port())).transpose()?;
        let dispatcher = Arc::new(Dispatcher::new(exec, ServerInfo { http_port, tcp_port, started: Instant::now() }));
        let token: Arc<str> = Arc::from(config.token.as_str());
        let (stop, stopped) = watch::channel(false);
        let serve_token = token.clone();
        let thread = std::thread::Builder::new()
            .name("simulacra-dev-api".into())
            .spawn(move || run(http, tcp, dispatcher, serve_token, stopped))?;
        events::bus().set_active(true);
        if let Some(path) = &config.discovery {
            if let Err(err) = discovery::write(path, &discovery::document(http_port, tcp_port, &token)) {
                eprintln!("simulacra: developer API discovery file not written ({}): {err}", path.display());
            }
        }
        Ok(Self { http_port, tcp_port, token, stop, thread: Some(thread), discovery: config.discovery.clone() })
    }
}

impl Drop for RunningServer {
    fn drop(&mut self) {
        let _ = self.stop.send(true);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
        events::bus().set_active(false);
        if let Some(path) = &self.discovery {
            discovery::remove(path);
        }
    }
}

fn bind(port: u16) -> std::io::Result<TcpListener> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, port))?;
    listener.set_nonblocking(true)?;
    Ok(listener)
}

/// The server thread: serves until stopped, then gives open requests [`GRACE`] to finish.
fn run(http: TcpListener, tcp: Option<TcpListener>, dispatcher: Arc<Dispatcher>, token: Arc<str>, stopped: watch::Receiver<bool>) {
    let runtime = match tokio::runtime::Builder::new_multi_thread().worker_threads(WORKERS).thread_name("simulacra-dev-api-worker").enable_all().build() {
        Ok(runtime) => runtime,
        Err(err) => return eprintln!("simulacra: developer API runtime failed to start: {err}"),
    };
    let deadline = stopped.clone();
    runtime.block_on(async move {
        tokio::select! {
            _ = serve_all(http, tcp, dispatcher, token, stopped) => {}
            _ = async {
                until_stopped(deadline).await;
                tokio::time::sleep(GRACE).await;
            } => {}
        }
    });
    runtime.shutdown_timeout(GRACE);
}

/// Serves HTTP (and TCP) until a stop is asked for.
async fn serve_all(http: TcpListener, tcp: Option<TcpListener>, dispatcher: Arc<Dispatcher>, token: Arc<str>, stopped: watch::Receiver<bool>) {
    let port = http.local_addr().map(|addr| addr.port()).unwrap_or_default();
    let app = router(Http::new(dispatcher.clone(), token.clone(), port));
    let Ok(http) = tokio::net::TcpListener::from_std(http) else { return };
    let http = axum::serve(http, app).with_graceful_shutdown(until_stopped(stopped.clone()));
    match tcp.and_then(|tcp| tokio::net::TcpListener::from_std(tcp).ok()) {
        Some(tcp) => {
            let _ = tokio::join!(http, super::tcp::serve(tcp, dispatcher, token, stopped));
        }
        None => {
            let _ = http.await;
        }
    }
}

/// Resolves once a stop is asked for (or the server handle is gone).
async fn until_stopped(mut stopped: watch::Receiver<bool>) {
    while !*stopped.borrow_and_update() {
        if stopped.changed().await.is_err() {
            return;
        }
    }
}
