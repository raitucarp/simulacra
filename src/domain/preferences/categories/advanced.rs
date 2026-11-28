//! Advanced: log level, developer mode and the developer API.

use super::super::choices::LogLevel;
use serde::{Deserialize, Serialize};

/// HTTP port of the developer API by default.
pub const DEFAULT_DEV_API_HTTP_PORT: u16 = 47613;
/// TCP (JSON-RPC) port of the developer API by default.
pub const DEFAULT_DEV_API_TCP_PORT: u16 = 47614;
/// Lowest port the developer API may use (below are the system's).
pub const MIN_DEV_API_PORT: u16 = 1024;

/// Diagnostics preferences.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AdvancedPrefs {
    /// Consumed by a later wave.
    pub log_level: LogLevel,
    /// Developer mode (Settings › Advanced): shows the developer rows; the developer API runs
    /// only while it is on.
    pub developer_options: bool,
    /// The developer API (`src/devapi`) runs while developer mode is on.
    pub dev_api: bool,
    pub dev_api_http_port: u16,
    pub dev_api_tcp_port: u16,
}

impl Default for AdvancedPrefs {
    fn default() -> Self {
        Self {
            log_level: LogLevel::default(),
            developer_options: false,
            dev_api: false,
            dev_api_http_port: DEFAULT_DEV_API_HTTP_PORT,
            dev_api_tcp_port: DEFAULT_DEV_API_TCP_PORT,
        }
    }
}

impl AdvancedPrefs {
    /// Ports below [`MIN_DEV_API_PORT`] fall back to the defaults.
    pub fn validated(self) -> Self {
        let port = |port: u16, default: u16| if port >= MIN_DEV_API_PORT { port } else { default };
        Self {
            dev_api_http_port: port(self.dev_api_http_port, DEFAULT_DEV_API_HTTP_PORT),
            dev_api_tcp_port: port(self.dev_api_tcp_port, DEFAULT_DEV_API_TCP_PORT),
            ..self
        }
    }
}
