//! Editor pieces of a draft row: identity line, text area and the first post's attachments.

use super::super::consts::{MODAL_FALLBACK_HANDLE, MODAL_TEXTAREA_WRAPPER_ID};
use super::super::assist::{assist_keys, assist_token};
use super::super::format_keys::handle_format_actions;
use super::super::keys::{is_submit_chord, SubmitPostDraft};
use super::super::preview::render_preview;
use super::quote_preview::render_quote_preview;
use super::{ComposerModalView, DraftEditor};
use gpui_kit::component::input::Textarea;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;

impl ComposerModalView {
    /// The author's handle. (A "> Community or topic" hint used to follow it; it looked like a
    /// picker but chose nothing, so it went: Q4.)
    pub(super) fn identity_line(&self) -> Div {
        let theme = &self.theme;
        let user_handle = self
            .profile
            .as_ref()
            .map(|p| p.display_handle())
            .unwrap_or_else(|| MODAL_FALLBACK_HANDLE.to_string());
        div()
            .flex()
            .items_center()
            .gap(theme.spacing_xs)
            .child(
                div()
                    .font_family(theme.font_family_display.clone())
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(theme.font_size_sm)
                    .text_color(theme.text_primary)
                    .child(user_handle),
            )
    }

    /// Quote preview, attachment inputs, attached images and attachment bar of the first post.
    pub(super) fn first_post_extras(&self, column: Div) -> Div {
        let theme = &self.theme;
        column
            .when_some(self.quote_target(), |this, target| {
                this.child(render_quote_preview(target, theme))
            })
            .when(self.is_link_input_open, |this| this.child(self.link_input_row()))
            .when(self.is_image_input_open, |this| this.child(self.image_input_row()))
            .children(self.media_tray())
            .children(self.file_tray()) // L12: the other files, as chips
            .when(!self.preview, |this| this.child(self.attachment_bar())) // U-06: no tools on text the preview hides
    }

    /// The draft's editor, or the draft as it will read once posted while previewing.
    pub(super) fn draft_body(&self, index: usize, draft: &DraftEditor) -> AnyElement {
        if self.preview {
            return render_preview(&draft.text, &self.theme);
        }
        self.textarea(index, draft).into_any_element()
    }

    /// Text area wrapper that submits on the action binding or a Ctrl/Cmd+Enter keystroke;
    /// the panel validates and explains a blocked submission.
    pub(super) fn textarea(&self, index: usize, draft: &DraftEditor) -> Stateful<Div> {
        let on_submit_action = self.callbacks.on_submit.clone();
        let on_submit_key = self.callbacks.on_submit.clone();
        let on_paste = self.callbacks.on_paste.clone();
        let wrapper = handle_format_actions(div().id((MODAL_TEXTAREA_WRAPPER_ID, index)), &draft.input);
        assist_keys(wrapper, &draft.assist)
            .w_full()
            .on_action(move |_: &SubmitPostDraft, window, cx| (on_submit_action)(window, cx))
            .capture_key_down(move |event: &KeyDownEvent, window, cx| {
                if is_submit_chord(&event.keystroke) {
                    window.prevent_default();
                    cx.stop_propagation();
                    (on_submit_key)(window, cx);
                }
            })
            .child(Textarea::new(&draft.input).bordered(false).token(assist_token(&self.theme)).on_paste(move |item, window, cx| on_paste(item, window, cx)).context_menu(super::super::text_menu::composer_text_menu(&draft.input)))
            .child(draft.assist.clone())
    }
}
