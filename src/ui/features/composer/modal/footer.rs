//! Modal footer: the format toolbar and post options, and the primary post (or
//! "post all") button.

use crate::ui::components::NamedButton;
use crate::ui::dev_ids;
use crate::ui::features::popovers::persona::{identity_button, with_persona_menu, PersonaChoices};
use super::super::consts::MODAL_SUBMIT_POST_BTN_ID;
use super::super::format::format_buttons;
use super::super::free_compose::free_button;
use super::super::preview::preview_button;
use super::super::feeling_bar::feeling_button;
use super::super::lock_picker::lock_button;
use super::super::schedule_picker::schedule_button;
use super::super::symbol_picker::symbol_picker;
use super::super::tint_picker::tint_picker;
use super::super::todo_help::todo_help_button;
use gpui_kit::prelude::FluentBuilder;
use super::ComposerModalView;
use gpui_kit::base::Disableable;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Selectable, Sizable};
use gpui_kit::*;
use rust_i18n::t;

/// Id of the button unfolding the tint and symbol rows.
const STYLE_BTN_ID: &str = dev_ids::COMPOSER_STYLE_TOGGLE;

/// The "Style" button, lit while the tint and symbol rows show.
fn style_button(open: bool, on_toggle: super::ModalActionCallback) -> Button {
    Button::new(STYLE_BTN_ID).ghost().small().selected(open).icon(gpui_kit::component::Icon::new(crate::ui::icons::LucideIcon::Palette)).named(t!("composer.style_toggle").to_string()).on_click(move |_, window, cx| on_toggle(window, cx))
}

/// Id scope of the modal's format buttons.
const MODAL_FORMAT_SCOPE: &str = "modal";

impl ComposerModalView {
    pub(super) fn footer(&self, can_post: bool) -> Div {
        let theme = &self.theme;
        let on_submit_btn = self.callbacks.on_submit.clone();
        let label = self.submit_label();
        div()
            .w_full()
            .px(theme.panel_padding)
            .py(theme.spacing_md)
            .border_t(theme.border_width_hairline)
            .border_color(theme.border)
            .flex()
            .items_center()
            .justify_between()
            .gap(theme.control_gap)
            // The tools give way; the post button never leaves the dialog
            .child(self.footer_tools())
            .child(
                div().flex_none().flex().items_center().gap(theme.control_gap).children((!self.is_editing()).then(|| self.identity_chip())).child(
                    Button::new(MODAL_SUBMIT_POST_BTN_ID)
                        .primary()
                        .small()
                        .disabled(!can_post)
                        .label(label.to_string())
                        .on_click(move |_, window, cx| {
                            (on_submit_btn)(window, cx);
                        }),
                ),
            )
    }

    /// U-60: who the post goes out as, beside the post button; it opens the persona menu.
    fn identity_chip(&self) -> impl IntoElement {
        let choices = PersonaChoices { personas: self.personas.clone(), active: self.profile.as_ref().map(|p| p.id.clone()), on_pick: self.callbacks.on_pick_persona.clone() };
        with_persona_menu(identity_button(dev_ids::COMPOSER_IDENTITY, self.profile.as_ref(), false, &self.theme), Anchor::BottomRight, &choices)
    }

    /// The primary button's label: save, post (all) or, with a moment picked (Y3), schedule (all).
    fn submit_label(&self) -> std::borrow::Cow<'static, str> {
        let scheduling = self.schedule.as_ref().and_then(|view| view.choice).is_some_and(|choice| choice.is_ok());
        match (self.is_editing(), scheduling, self.drafts.len() > 1) {
            (true, _, _) => t!("data.edit.save"),
            (false, true, true) => t!("composer.schedule_all_button"),
            (false, true, false) => t!("composer.schedule_button"),
            (false, false, true) => t!("composer.post_all_button"),
            (false, false, false) => t!("composer.post_button"),
        }
    }

    /// The tint picker of the thread (sb C3), between the drafts and the footer.
    pub(super) fn tint_row(&self) -> Div {
        let theme = &self.theme;
        div()
            .w_full()
            .px(theme.panel_padding)
            .py(theme.spacing_xs)
            .border_t(theme.border_width_hairline)
            .border_color(theme.border_subtle)
            .child(tint_picker(self.tint, self.callbacks.on_pick_tint.clone(), theme))
    }

    /// The symbol picker of the first post (S5), under the tint row.
    pub(super) fn symbol_row(&self) -> Div {
        let theme = &self.theme;
        let picker = symbol_picker(&self.symbols, self.callbacks.on_pick_symbol.clone(), self.callbacks.on_toggle_symbol_search.clone(), theme);
        div().w_full().px(theme.panel_padding).py(theme.spacing_xs).border_t(theme.border_width_hairline).border_color(theme.border_subtle).child(picker)
    }

    /// The preview toggle, the format toolbar (acting on the last focused draft; hidden while
    /// previewing) and the post options (the audience line sits in the header).
    fn footer_tools(&self) -> Div {
        let theme = &self.theme;
        let toggle = preview_button(MODAL_FORMAT_SCOPE, self.preview, self.callbacks.on_toggle_preview.clone());
        let off = self.feeling.is_some(); // U-05: a feeling goes without the draft's text tools, tint and attachments
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .gap(theme.control_gap)
            .child(toggle.disabled(off))
            .when(!self.preview && !off, |row| row.child(format_buttons(MODAL_FORMAT_SCOPE, self.callbacks.on_format.clone(), theme)))
            .child(style_button(self.style_open, self.callbacks.on_toggle_style.clone()).disabled(off))
            .when(self.can_schedule(), |row| row.child(schedule_button(self.schedule.is_some(), self.callbacks.on_toggle_schedule.clone())))
            .when(!self.is_editing(), |row| row.child(lock_button(self.lock.is_some(), self.callbacks.on_toggle_lock.clone()))) // X3; U-05: a feeling can be locked and scheduled too
            .when(!self.is_editing(), |row| row.child(feeling_button(self.feeling.is_some(), self.callbacks.on_toggle_feeling.clone()))) // M2
            .when(!self.is_editing(), |row| row.child(free_button(self.free.is_some(), self.callbacks.on_toggle_free.clone()).disabled(off))) // T2
            .child(todo_help_button(self.todo_help, self.callbacks.on_toggle_todo_help.clone()).disabled(off)) // D1
    }
}
