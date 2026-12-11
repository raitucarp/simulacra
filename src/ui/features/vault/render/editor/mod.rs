//! The add / edit form, by progressive disclosure: the basics first (title, kind, creators,
//! date, text), then publication, classification and abstract sections on demand.

mod controls;
mod sections;

use crate::ui::components::DevId;
use crate::ui::dev_ids;
use super::common::{card, section_heading};
use crate::domain::document::record::DocumentKind;
use crate::ui::features::vault::editor::fields::TextField;
use crate::ui::features::vault::panel::VaultPanel;
use crate::ui::features::vault::text::kind_label;
use crate::ui::icons::LucideIcon;
use crate::ui::illustration::{Illustration, IllustrationKind};
use crate::ui::features::vault::panel::{SaveDocument, VAULT_EDITOR_KEY_CONTEXT};
use crate::ui::keymap::{chord_for, chord_text, ShortcutTarget};
use controls::{frame, labelled};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::Textarea;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;
use rust_i18n::t;

const EDITOR_SCROLL_ID: &str = dev_ids::VAULT_EDITOR;
const CANCEL_ID: &str = dev_ids::VAULT_EDITOR_CANCEL;
const SAVE_ID: &str = dev_ids::VAULT_EDITOR_SAVE;
const KIND_CHIPS_ID: &str = "vault-kind";

impl VaultPanel {
    pub(super) fn render_editor(&self, editing: bool, compact: bool, cx: &mut Context<Self>) -> AnyElement {
        let theme = &self.theme;
        let title = if editing { t!("vault.edit_document") } else { t!("vault.add_document") }.to_string();
        let column = div()
            .w_full()
            .max_w(theme.vault_editor_width)
            .flex()
            .flex_col()
            .gap(theme.section_gap)
            .child(self.render_editor_bar(title, cx))
            .child(self.render_basics(compact, cx))
            .children(self.render_sections(compact, cx));
        let scroll = div().dev_id(EDITOR_SCROLL_ID).flex_1().min_h_0().overflow_y_scrollbar().p(theme.panel_padding).flex().flex_col().items_center().child(column);
        div()
            .size_full()
            .flex()
            .flex_col()
            .key_context(VAULT_EDITOR_KEY_CONTEXT)
            .on_action(cx.listener(|this, _: &SaveDocument, _, cx| this.save_editor(cx))) // U-04: Ctrl+S
            .child(scroll)
            .child(self.render_editor_footer(cx))
            .into_any_element()
    }

    fn render_editor_bar(&self, title: String, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = &self.theme;
        div()
            .flex()
            .items_center()
            .gap(theme.control_gap)
            .child(self.render_back_bar(cx))
            .child(div().font_family(theme.font_family_display.clone()).text_size(theme.font_size_lg).font_weight(FontWeight::BOLD).text_color(theme.text_primary).child(title))
    }

    fn render_basics(&self, compact: bool, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = &self.theme;
        let kind = self.choice_row(KIND_CHIPS_ID, DocumentKind::ALL, Some(self.editor.choices.kind), kind_label, |draft, kind| {
            if let Some(kind) = kind {
                draft.kind = kind;
            }
        }, cx);
        let who_when = pair(compact, theme)
            .child(self.text_field(TextField::Creators, Some(t!("vault.hint.creators_roles").to_string())))
            .child(self.text_field(TextField::Date, Some(t!("vault.hint.date_note").to_string())));
        let content = frame(Textarea::new(&self.editor.content).bordered(false), false, theme);
        card(theme)
            .child(section_heading(t!("vault.section.basics").to_string(), theme))
            .child(self.text_field(TextField::Title, None))
            .child(labelled(t!("vault.field.kind").to_string(), None, None, self.with_kind_art(kind), theme))
            .child(who_when)
            .child(labelled(t!("vault.field.content").to_string(), Some(t!("vault.hint.content_note").to_string()), None, content, theme))
    }

    /// The kind chips beside the chosen kind's illustration.
    fn with_kind_art(&self, chips: Div) -> Div {
        let art = Illustration::asset(self.editor.choices.kind.illustration(), IllustrationKind::TraitCard).width(self.theme.vault_kind_art_width);
        div().flex().items_center().gap(self.theme.stack_gap).child(art).child(chips.flex_1())
    }

    /// The footer under the form, always in view (U-04): whether edits wait, Cancel and Save.
    fn render_editor_footer(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = &self.theme;
        let dirty = self.editor.is_dirty(cx);
        let keys = chord_for(ShortcutTarget::SaveDocument).map(chord_text).unwrap_or_default();
        let status = if dirty { t!("vault.editor.unsaved", keys = keys) } else { t!("vault.editor.save_hint", keys = keys) }.to_string();
        let tone = if dirty { theme.text_secondary } else { theme.text_muted };
        let dot = dirty.then(|| div().flex_none().size(theme.dot_size_sm).rounded(theme.radius_full).bg(theme.warning));
        let note = div().flex_1().min_w_0().flex().items_center().gap(theme.inline_gap).text_size(theme.font_size_hint).text_color(tone).children(dot).child(div().min_w_0().truncate().child(status));
        let cancel = Button::new(CANCEL_ID).ghost().small().label(t!("composer.cancel").to_string()).on_click(cx.listener(|this, _, window, cx| this.go_back(window, cx)));
        let save = Button::new(SAVE_ID).primary().small().icon(Icon::new(LucideIcon::Check)).label(t!("vault.save").to_string()).on_click(cx.listener(|this, _, _, cx| this.save_editor(cx)));
        let row = div().w_full().max_w(theme.vault_editor_width).flex().items_center().gap(theme.control_gap).child(note).child(cancel).child(save);
        let bar = div().dev_id(dev_ids::VAULT_EDITOR_FOOTER).flex_none().w_full().px(theme.panel_padding).py(theme.spacing_sm);
        bar.border_t(theme.border_width_hairline).border_color(theme.border).bg(theme.bg_elevated).flex().justify_center().child(row)
    }
}

/// Two fields side by side (stacked on compact windows).
pub(super) fn pair(compact: bool, theme: &crate::theme::ThemeTokens) -> Div {
    let row = div().flex().gap(theme.stack_gap);
    if compact {
        row.flex_col()
    } else {
        row.items_start()
    }
}
