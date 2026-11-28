//! When the server runs and how: the Settings switches, or the automation override from the
//! environment (a throwaway profile driven by the capture runner).
//!
//! Resolution is pure (the environment lookup is injected) so it is unit tested.

use super::token;
use std::path::{Path, PathBuf};

/// `1` (or `true`, `on`, `yes`) starts the server whatever the settings say.
pub const ENV_ENABLE: &str = "SIMULACRA_DEV_API";
/// A fixed token (at least 16 printable characters) instead of a generated one.
pub const ENV_TOKEN: &str = "SIMULACRA_DEV_API_TOKEN";
/// HTTP port override (`0` picks a free port).
pub const ENV_HTTP_PORT: &str = "SIMULACRA_DEV_API_HTTP_PORT";
/// TCP port override (`0` picks a free port, `off` disables the TCP listener).
pub const ENV_TCP_PORT: &str = "SIMULACRA_DEV_API_TCP_PORT";
pub const DEFAULT_HTTP_PORT: u16 = 47613;
pub const DEFAULT_TCP_PORT: u16 = 47614;
/// The discovery file, next to the database.
pub const DISCOVERY_FILE: &str = "dev-api.json";

/// What the environment asks for.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EnvOverride {
    pub forced: bool,
    pub token: Option<String>,
    pub http_port: Option<u16>,
    /// `Some(None)` disables the TCP listener.
    pub tcp_port: Option<Option<u16>>,
}

impl EnvOverride {
    /// Reads the override through `env`.
    pub fn read(env: &dyn Fn(&str) -> Option<String>) -> Self {
        let value = |key: &str| env(key).map(|v| v.trim().to_string()).filter(|v| !v.is_empty());
        let forced = value(ENV_ENABLE).is_some_and(|v| matches!(v.to_ascii_lowercase().as_str(), "1" | "true" | "on" | "yes"));
        let token = value(ENV_TOKEN).filter(|t| token::acceptable(t));
        let http_port = value(ENV_HTTP_PORT).and_then(|v| v.parse().ok());
        let tcp_port = value(ENV_TCP_PORT).map(|v| if v.eq_ignore_ascii_case("off") { None } else { v.parse().ok() });
        Self { forced, token, http_port, tcp_port }
    }

    /// The override of this process.
    pub fn from_process() -> Self {
        Self::read(&|key| std::env::var(key).ok())
    }
}

/// The settings that decide whether the server runs (Settings › Advanced).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DevApiPrefs {
    pub developer_mode: bool,
    pub api_enabled: bool,
    pub http_port: u16,
    pub tcp_port: u16,
}

/// Everything the server needs to start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServerConfig {
    pub http_port: u16,
    pub tcp_port: Option<u16>,
    pub token: String,
    /// Where the discovery file goes (`None`: not written).
    pub discovery: Option<PathBuf>,
}

/// The configuration to run with, or `None` when the server should be off. `token` is the
/// session's current token (kept across restarts until regenerated).
pub fn resolve(prefs: DevApiPrefs, env: &EnvOverride, token: &str, data_dir: Option<&Path>) -> Option<ServerConfig> {
    if !env.forced && !(prefs.developer_mode && prefs.api_enabled) {
        return None;
    }
    let http_port = env.http_port.unwrap_or(prefs.http_port);
    let tcp_port = env.tcp_port.unwrap_or(Some(prefs.tcp_port));
    let token = env.token.clone().unwrap_or_else(|| token.to_string());
    let discovery = data_dir.map(|dir| dir.join(DISCOVERY_FILE));
    Some(ServerConfig { http_port, tcp_port, token, discovery })
}

/// The folder of the database file (`<data dir>`), where the discovery file is written.
pub fn data_dir_of(database: &str) -> Option<PathBuf> {
    Path::new(database).parent().filter(|dir| !dir.as_os_str().is_empty()).map(Path::to_path_buf)
}

#[cfg(test)]
mod tests;
