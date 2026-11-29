//! Settings › Advanced › Developer API (WS1): the status row, the token and explorer buttons and
//! the title-bar badge. Builds without the `dev-api` feature say the API is not available.

use super::super::view::AppView;
use crate::domain::preferences::ToastKind;
use crate::ui::features::settings::{DevApiView, SettingsCommand};
use gpui_kit::component::notification::Notification;
use gpui_kit::*;
use rust_i18n::t;

impl AppView {
    /// What the status row says.
    pub(crate) fn dev_api_view(&self, cx: &App) -> DevApiView {
        #[cfg(feature = "dev-api")]
        {
            let advanced = &self.state.preferences().advanced;
            let status = crate::devapi::host::status(cx);
            let line = match (status.running, &status.error) {
                (Some((http, Some(tcp))), _) => t!("devapi.status.running", url = format!("http://127.0.0.1:{http}"), tcp = tcp),
                (Some((http, None)), _) => t!("devapi.status.running_http", url = format!("http://127.0.0.1:{http}")),
                (None, Some(error)) => t!("devapi.status.error", error = error),
                (None, None) if !advanced.developer_options => t!("devapi.status.needs_mode"),
                (None, None) => t!("devapi.status.stopped"),
            };
            DevApiView { running: status.running.is_some(), line: line.to_string() }
        }
        #[cfg(not(feature = "dev-api"))]
        {
            let _ = cx;
            DevApiView { running: false, line: t!("devapi.status.unavailable").to_string() }
        }
    }

    /// The title-bar badge (`DEV API · :47613`) while the server runs.
    pub(crate) fn dev_api_badge(&self, cx: &App) -> Option<String> {
        #[cfg(feature = "dev-api")]
        return crate::devapi::host::status(cx).running.filter(|_| !crate::ui::features::splash::launch::LaunchMode::current().is_background()).map(|(http, _)| t!("devapi.badge", port = http).to_string());
        #[cfg(not(feature = "dev-api"))]
        {
            let _ = cx;
            None
        }
    }

    /// Copy token, Regenerate token, Open API explorer.
    pub(crate) fn run_dev_api_command(&mut self, command: SettingsCommand, window: &mut Window, cx: &mut Context<Self>) {
        #[cfg(feature = "dev-api")]
        {
            let status = crate::devapi::host::status(cx);
            let note = match (command, status.running) {
                (SettingsCommand::CopyDevApiToken, _) => {
                    cx.write_to_clipboard(ClipboardItem::new_string(status.token));
                    Notification::success(t!("devapi.toast.token_copied").to_string())
                }
                (SettingsCommand::RegenerateDevApiToken, _) => {
                    let prefs = self.state.preferences().clone();
                    crate::devapi::host::regenerate_token(&prefs, cx);
                    Notification::success(t!("devapi.toast.token_regenerated").to_string())
                }
                (_, Some((http, _))) => {
                    cx.open_url(&format!("http://127.0.0.1:{http}/explorer#token={}", status.token));
                    return;
                }
                (_, None) => Notification::info(t!("devapi.toast.not_running").to_string()),
            };
            self.toast(ToastKind::Confirmation, note, window, cx);
        }
        #[cfg(not(feature = "dev-api"))]
        {
            let _ = command;
            self.toast(ToastKind::Confirmation, Notification::info(t!("devapi.status.unavailable").to_string()), window, cx);
        }
    }
}
