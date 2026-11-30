//! The app side of the developer API: a gpui global that owns the running server, starts and
//! stops it as the settings (or the environment) say, and the foreground task that runs
//! main-side calls against the main window ([`exec`]).

mod bridge;
mod exec;

#[cfg(any(test, feature = "codegen"))]
pub(crate) use exec::TABS as NAV_TABS;

use super::config::{data_dir_of, resolve, DevApiPrefs, EnvOverride, ServerConfig};
use super::dispatch::ChannelExecutor;
use super::server::RunningServer;
use super::token;
use crate::domain::preferences::Preferences;
use crate::ui::features::shell::AppView;
use crate::ui::features::splash::AppRoot;
use gpui_kit::{AnyWindowHandle, App, Global, WeakEntity};
use std::path::PathBuf;
use std::sync::Arc;

/// The main window, its root view and its shell.
#[derive(Clone)]
pub struct MainWindow {
    pub handle: AnyWindowHandle,
    pub root: WeakEntity<AppRoot>,
    pub view: WeakEntity<AppView>,
}

/// What the Settings rows and the title-bar badge show.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DevApiStatus {
    /// `(http, tcp)` ports while running.
    pub running: Option<(u16, Option<u16>)>,
    /// Why the server did not start (a busy port…).
    pub error: Option<String>,
    pub token: String,
    /// The environment forces the server on.
    pub forced: bool,
}

/// The global.
pub struct DevApiHost {
    env: EnvOverride,
    token: String,
    config: Option<ServerConfig>,
    server: Option<RunningServer>,
    error: Option<String>,
    main: Option<MainWindow>,
    data_dir: Option<PathBuf>,
    /// Bumped on every start, so a stale watch task stops.
    generation: u64,
    /// The main window's route, appearance and size as last reported (see `bridge`).
    last_facts: Option<(serde_json::Value, serde_json::Value, serde_json::Value)>,
}

impl Global for DevApiHost {}

/// Remembers the main window and applies the settings (starts the server when they, or the
/// environment, say so). Called whenever a shell was built.
pub fn attach(main: MainWindow, prefs: &Preferences, database: Option<String>, cx: &mut App) {
    if !cx.has_global::<DevApiHost>() {
        let env = EnvOverride::from_process();
        let token = env.token.clone().unwrap_or_else(token::generate);
        cx.set_global(DevApiHost { env, token, config: None, server: None, error: None, main: None, data_dir: None, generation: 0, last_facts: None });
        // Stopping the server removes the discovery file.
        cx.on_app_quit(|cx| {
            if cx.has_global::<DevApiHost>() {
                cx.global_mut::<DevApiHost>().server = None;
            }
            async {}
        })
        .detach();
    }
    let host = cx.global_mut::<DevApiHost>();
    host.main = Some(main);
    host.data_dir = database.as_deref().and_then(data_dir_of);
    sync(prefs, cx);
}

/// The settings' view of the server.
pub fn prefs_of(prefs: &Preferences) -> DevApiPrefs {
    let advanced = &prefs.advanced;
    DevApiPrefs { developer_mode: advanced.developer_options, api_enabled: advanced.dev_api, http_port: advanced.dev_api_http_port, tcp_port: advanced.dev_api_tcp_port }
}

/// Starts, restarts or stops the server to match `prefs`.
pub fn sync(prefs: &Preferences, cx: &mut App) {
    let Some(host) = cx.try_global::<DevApiHost>() else { return };
    let wanted = resolve(prefs_of(prefs), &host.env, &host.token, host.data_dir.as_deref());
    if wanted == host.config && (host.server.is_some() || host.error.is_some()) {
        return;
    }
    let host = cx.global_mut::<DevApiHost>();
    host.server = None;
    host.error = None;
    host.config = wanted.clone();
    let Some(config) = wanted else { return };
    let (executor, jobs) = ChannelExecutor::new();
    match RunningServer::start(&config, Arc::new(executor)) {
        Ok(server) => {
            eprintln!("simulacra: developer API on http://127.0.0.1:{} (TCP {:?})", server.http_port, server.tcp_port);
            host.server = Some(server);
            host.generation += 1;
            let generation = host.generation;
            bridge::spawn(jobs, generation, cx);
        }
        Err(err) => host.error = Some(format!("{err}")),
    }
}

/// A fresh token (the running server restarts with it).
pub fn regenerate_token(prefs: &Preferences, cx: &mut App) {
    if !cx.has_global::<DevApiHost>() {
        return;
    }
    let host = cx.global_mut::<DevApiHost>();
    host.token = token::generate();
    host.env.token = None;
    host.config = None;
    sync(prefs, cx);
}

/// What the server is doing.
pub fn status(cx: &App) -> DevApiStatus {
    let Some(host) = cx.try_global::<DevApiHost>() else { return DevApiStatus::default() };
    let running = host.server.as_ref().map(|server| (server.http_port, server.tcp_port));
    let token = host.server.as_ref().map(|server| server.token.to_string()).unwrap_or_else(|| host.token.clone());
    DevApiStatus { running, error: host.error.clone(), token, forced: host.env.forced }
}

/// The main window, while it is attached.
pub(crate) fn main_window(cx: &App) -> Option<MainWindow> {
    cx.try_global::<DevApiHost>().and_then(|host| host.main.clone())
}

/// Whether the app was started for automation (`SIMULACRA_DEV_API=1`).
pub(crate) fn is_automation(cx: &App) -> bool {
    cx.try_global::<DevApiHost>().is_some_and(|host| host.env.forced)
}

/// Whether the watch task of `generation` should keep running.
pub(crate) fn is_current(generation: u64, cx: &App) -> bool {
    cx.try_global::<DevApiHost>().is_some_and(|host| host.generation == generation && host.server.is_some())
}
