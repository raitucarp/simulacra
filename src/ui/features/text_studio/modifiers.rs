//! The Modifiers tab: "Add modifier", the stack top to bottom (or its illustrated empty state),
//! and the footer that bakes the whole stack in.

use super::add_menu::add_button;
use super::guide::guide_card;
use super::modifier_card::modifier_card;
use super::{family_art, picture, send, tr, StudioEvent, StudioView};
use crate::domain::text_ops::Family;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::features::guides::{coach_mark, CoachMark};
use crate::ui::icons::LucideIcon;
use crate::ui::illustration::{EmptyKey, Illustration};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::base::Disableable;
use gpui_kit::*;

/// An empty stack: its picture, what a stack does, and the families to start from.
fn empty_stack(view: &StudioView) -> impl IntoElement {
    let theme = &view.theme;
    let art = Illustration::empty(EmptyKey::StudioEmpty).width(theme.review_empty_art_width);
    let families = Family::ALL.iter().filter(|family| !matches!(family, Family::Material | Family::Camera)).map(|family| {
        let name = div().text_size(theme.font_size_2xs).text_color(theme.text_secondary).child(tr(&format!("studio.family.{}", family.key())));
        div().flex().flex_col().items_center().gap(theme.spacing_3xs).child(picture(family_art(*family), theme.icon_size_2xl)).child(name)
    });
    div()
        .dev_id(dev_ids::STUDIO_EMPTY)
        .w_full()
        .flex()
        .flex_col()
        .items_center()
        .gap(theme.spacing_sm)
        .py(theme.spacing_md)
        .child(art)
        .child(div().text_size(theme.font_size_sm).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(tr("studio.empty.title")))
        .child(div().text_size(theme.font_size_xs).text_center().text_color(theme.text_muted).child(tr("studio.empty.body")))
        .child(div().flex().flex_wrap().justify_center().gap(theme.control_gap).children(families))
}

/// The tab.
pub(super) fn modifiers_tab(view: &StudioView) -> Div {
    let theme = &view.theme;
    let top = div().flex().items_center().gap(theme.control_gap).child(add_button(view)).children(coach_mark(CoachMark::StudioStack, theme)).child(div().flex_1()).child(live_note(view));
    let stack: AnyElement = if view.studio.stack.is_empty() {
        empty_stack(view).into_any_element()
    } else {
        let cards = view.studio.stack.modifiers.iter().zip(&view.run.stages).enumerate().map(|(index, (modifier, stage))| modifier_card(modifier, stage, index, view));
        div().dev_id(dev_ids::STUDIO_STACK).flex().flex_col().gap(theme.spacing_sm).children(cards).into_any_element()
    };
    div().flex().flex_col().gap(theme.stack_gap).children(view.guide_open.then(|| guide_card(view))).child(top).child(stack)
}

/// "Kept live": the stack re-applies whenever the text changes.
fn live_note(view: &StudioView) -> Div {
    let theme = &view.theme;
    let icon = Icon::new(LucideIcon::RefreshCw).size(theme.icon_size_xs).text_color(theme.accent_success_text);
    div().flex().items_center().gap(theme.spacing_3xs).text_size(theme.font_size_2xs).text_color(theme.text_muted).child(icon).child(tr("studio.live"))
}

/// "Apply all": the stack baked into a new version (or the editor, or a quoting post).
pub(super) fn footer(view: &StudioView) -> Div {
    let theme = &view.theme;
    let key = match (view.from_editor, view.agent_post) {
        (true, _) => "studio.apply_all_editor",
        (false, true) => "studio.apply_all_quote",
        (false, false) => "studio.apply_all",
    };
    let waiting = view.run.waiting().count() > 0;
    let apply = Button::new(dev_ids::STUDIO_APPLY_ALL)
        .primary()
        .small()
        .icon(Icon::new(LucideIcon::Check))
        .label(tr(key))
        .disabled(view.studio.stack.is_empty() || waiting)
        .on_click(send(&view.on_event, StudioEvent::Apply(None)));
    let note = waiting.then(|| div().flex_1().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(tr("studio.waiting_note")));
    div().w_full().flex().items_center().justify_end().gap(theme.control_gap).children(note).children(coach_mark(CoachMark::StudioApply, theme)).child(apply)
}
