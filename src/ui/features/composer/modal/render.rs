//! Modal shell: scrim backdrop and the dialog stacking header, context, thread, notice and footer.

use crate::ui::components::DevId;
use crate::ui::components::restore_bar;
use super::super::consts::{COMPOSER_KEY_CONTEXT, MODAL_BACKDROP_ID, MODAL_DIALOG_ID, MODAL_TRAP_ID};
use super::super::feeling_bar::feeling_row;
use super::super::lock_picker::lock_row;
use super::super::schedule_picker::schedule_row;
use super::super::todo_help::todo_help_card;
use super::super::todo_suggest::todo_suggest_row;
use super::super::version_picker::version_row;
use super::reply_context::render_reply_context;
use super::ComposerModalView;
use crate::ui::atoms::ElevationExt;
use gpui_kit::base::FocusTrapElement;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

impl RenderOnce for ComposerModalView {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let on_close_backdrop = self.callbacks.on_backdrop.clone();
        div()
            .dev_id(MODAL_BACKDROP_ID)
            .absolute()
            .inset_0()
            .occlude()
            .bg(self.theme.bg_scrim)
            .flex()
            .items_center()
            .justify_center()
            .on_click(move |_, window, cx| (on_close_backdrop)(window, cx)) // U-29: a click, not a press; the composer ignores it while it holds work
            .child(self.trapped())
    }
}

impl ComposerModalView {
    /// The dialog in its own key context, with Tab kept inside it (U-27).
    fn trapped(&self) -> impl IntoElement {
        let dialog = crate::ui::motion::MotionExt::slide_up(crate::ui::components::observed(self.dialog()), MODAL_DIALOG_ID, &self.theme);
        div().key_context(COMPOSER_KEY_CONTEXT).child(dialog).focus_trap(MODAL_TRAP_ID, &self.focus)
    }

    fn dialog(&self) -> Stateful<Div> {
        let theme = &self.theme;
        let drop_border = theme.accent_brand;
        div()
            .id(MODAL_DIALOG_ID)
            .w(theme.modal_composer_width)
            .max_h(theme.modal_composer_max_height)
            .rounded(theme.radius_lg)
            .border(theme.border_width_hairline)
            .border_color(theme.border)
            .bg(theme.bg_elevated)
            .elevation_shadow(theme)
            .flex()
            .flex_col()
            .overflow_hidden()
            .on_mouse_down(MouseButton::Left, |_ev, _window, cx| {
                cx.stop_propagation();
            })
            // Images dragged over the dialog are attached when dropped (sb C3)
            .drag_over::<ExternalPaths>(move |style, _, _, _| style.border_color(drop_border))
            // 1. Header: Cancel, Title, Options
            .child(self.header())
            .when_some(self.restore.clone(), |this, bar| this.child(div().w_full().px(theme.panel_padding).pt(theme.spacing_md).child(crate::ui::components::observed(restore_bar(bar, theme))))) // 1a. A draft kept for this place, offered back (U-02)
            // 2. Parent Context (if Reply mode)
            .when_some(self.reply_parent(), |this, parent| {
                this.child(render_reply_context(parent, theme))
            })
            .when(self.feeling.is_none(), |this| this.child(self.thread_body())) // 3. Thread: one editor per post, then "Add to thread" (M2: a feeling leaves it aside)
            .when_some(self.feeling.as_ref(), |this, view| this.child(feeling_row(view, self.callbacks.on_pick_feeling.clone(), self.callbacks.on_feeling_step.clone(), self.callbacks.on_submit.clone(), theme))) // 3a. The feeling bar (M2)
            .when_some(self.todo_suggest.as_ref(), |this, view| this.child(todo_suggest_row(view, theme))) // 3b. Completing the to-do word at the cursor (D11)
            .when_some(self.notice.clone(), |this, notice| this.child(self.notice_row(notice))) // 4. Why the thread cannot be posted (or why publishing failed)
            .when(self.style_open, |this| this.child(self.tint_row()).child(self.symbol_row())) // 5, 5b. The thread's tint (sb C3) and the first post's symbols (S5), behind "Style"
            .when_some(self.version.as_ref(), |this, view| this.child(version_row(view, theme))) // 5c. The version an edit makes (V3)
            .when_some(self.schedule.as_ref(), |this, view| this.child(schedule_row(view, theme))) // 6. When the thread goes out, while the picker is open (Y3)
            .when_some(self.lock.as_ref(), |this, view| this.child(lock_row(view, theme))) // 6a. The lock password, while the row is open (X3)
            .when(self.todo_help, |this| this.child(todo_help_card(theme))) // 6b. The to-do syntax help (D1)
            // 7. Modal Footer: Privacy indicator & Post button
            .child(self.footer(self.can_post))
    }
}
