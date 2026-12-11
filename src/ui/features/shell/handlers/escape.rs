//! Escape closes the writing window (its menus, suggestion list and option rows take Escape first), and what the shell
//! opens without giving it the keyboard: the language and network
//! menus, the import sheet and the atomicity sheet, then the vault's reader, form or facet drawer. The key reaches
//! the shell root from wherever focus is. Before, Escape left these open, and the next click
//! anywhere was spent closing the menu.

use super::super::view::AppView;
use crate::state::NavigationTab;
use gpui_kit::component::WindowExt;
use gpui_kit::*;

const ESCAPE_KEY: &str = "escape";

impl AppView {
    /// Closes the writing window (asking first when it holds work), else the open menu, else the
    /// import sheet; any other key passes on.
    pub(in crate::ui::features::shell) fn on_shell_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if event.keystroke.key != ESCAPE_KEY {
            return;
        }
        if self.composer_modal.read(cx).is_open() && !window.has_active_dialog(cx) {
            cx.stop_propagation(); // U-01: its innermost layer first; the window last, asking before it throws a thread away
            self.composer_modal.update(cx, |panel, cx| panel.escape(window, cx));
        } else if self.chrome.workspace_menu.is_open() {
            self.chrome.workspace_menu.close();
            cx.stop_propagation();
            cx.notify();
        } else if self.import.pasted.is_some() {
            cx.stop_propagation();
            self.dismiss_paste(window, cx); // U-08: the paste chip, wherever the keyboard went
        } else if self.import.session.is_some() {
            cx.stop_propagation();
            self.request_close_import(window, cx); // U-04: asks first while there are changes
        } else if self.thinking.atomic_sheet.take().is_some() {
            cx.stop_propagation();
            cx.notify();
        } else if self.state.active_tab == NavigationTab::Knowledge && self.vault.panel.update(cx, |panel, cx| panel.escape(window, cx)) {
            cx.stop_propagation();
        }
    }
}
