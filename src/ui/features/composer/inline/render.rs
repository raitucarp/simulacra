//! Render implementation of the isolated inline composer view.

use crate::ui::components::NamedButton;
use super::super::assist::{assist_keys, assist_token};
use super::super::avatar::composer_avatar;
use super::super::consts::{
    HASHTAG_TOKEN, INLINE_FALLBACK_INITIAL, INLINE_TEXTAREA_WRAPPER_ID, INSERT_LINK_BTN_ID,
    INSERT_TAG_BTN_ID, SUBMIT_POST_BTN_ID, WIKILINK_OPEN_TOKEN,
};
use super::super::format::{apply_format, FormatCallback};
use super::super::format_keys::handle_format_actions;
use super::super::keys::{is_submit_chord, SubmitPostDraft};
use super::super::messages::render_notice;
use super::super::snippet::insert_token;
use super::layout::{avatar_column, composer_row, editor_column, toolbar};
use super::PostComposerView;
use crate::domain::MAX_POST_CHARS;
use crate::ui::icons::LucideIcon;
use gpui_kit::base::Disableable;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Textarea, TextareaState};
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;
use rust_i18n::t;
use std::rc::Rc;

impl Render for PostComposerView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = &self.theme;
        let avatar = composer_avatar(
            self.profile.as_ref(),
            INLINE_FALLBACK_INITIAL,
            theme.avatar_size_lg,
            theme,
        );
        let actions = toolbar(
            insert_token_button(
                (INSERT_LINK_BTN_ID, LucideIcon::Link2, t!("composer.insert_link").to_string()),
                WIKILINK_OPEN_TOKEN,
                &self.composer_input,
            ),
            insert_token_button(
                (INSERT_TAG_BTN_ID, LucideIcon::Hash, t!("composer.insert_tag").to_string()),
                HASHTAG_TOKEN,
                &self.composer_input,
            ),
            self.format_tools(cx),
            self.submit_button(cx),
            self.draft_length,
            theme,
        );
        let notice = self.notice(cx).map(|text| render_notice(text, theme));
        composer_row(
            avatar_column(avatar, theme),
            editor_column(self.editor(cx), notice, actions, theme),
            theme,
        )
    }
}

impl PostComposerView {
    fn submit_button(&self, cx: &mut Context<Self>) -> Button {
        Button::new(SUBMIT_POST_BTN_ID)
            .primary()
            .small()
            .disabled(self.draft_length == 0 || self.draft_length > MAX_POST_CHARS)
            .label(t!("composer.post_button").to_string())
            .on_click(cx.listener(|this, _, window, cx| {
                this.submit(window, cx);
            }))
    }

    /// Textarea wrapper that submits on the action binding or a Ctrl/Cmd+Enter keystroke.
    pub(super) fn textarea(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let wrapper = handle_format_actions(div().id(INLINE_TEXTAREA_WRAPPER_ID), &self.composer_input);
        assist_keys(wrapper, &self.assist)
            .w_full()
            .on_action(cx.listener(|this, _: &SubmitPostDraft, window, cx| {
                this.submit(window, cx);
            }))
            .capture_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if is_submit_chord(&event.keystroke) {
                    window.prevent_default();
                    cx.stop_propagation();
                    this.submit(window, cx);
                }
            }))
            .child(Textarea::new(&self.composer_input).bordered(false).token(assist_token(&self.theme)).context_menu(super::super::text_menu::composer_text_menu(&self.composer_input)))
            .child(self.assist.clone())
    }
}

/// Id scope of the inline composer's format buttons.
pub(super) const INLINE_FORMAT_SCOPE: &str = "inline";

/// Format callback acting on the inline draft.
pub(super) fn format_input(input: &Entity<TextareaState>) -> FormatCallback {
    let input = input.clone();
    Rc::new(move |mark, window, cx| apply_format(&input, mark, window, cx))
}

/// Ghost `(id, icon, tooltip)` button inserting `token` at the draft cursor as a new word.
fn insert_token_button(
    (id, icon, tooltip): (&'static str, LucideIcon, String),
    token: &'static str,
    composer_input: &Entity<TextareaState>,
) -> Button {
    let entity = composer_input.clone();
    Button::new(id)
        .ghost()
        .small()
        .icon(Icon::new(icon))
        .named(tooltip)
        .on_click(move |_, window, cx| insert_token(&entity, token, window, cx))
}
