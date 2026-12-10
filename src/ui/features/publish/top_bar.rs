//! The Arrange screen: a top bar (back, title, template picker, metadata, Publish ▸), the
//! template cards or metadata sheet when open, then the Shelf, the Chain and the Preview side
//! by side.

use crate::ui::components::NamedButton;
use super::{send, ArrangeView, PublishAction, PublishEvent};
use crate::theme::ThemeTokens;
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use crate::ui::illustration::{Illustration, PublishArt};
use crate::ui::menus::render_menu;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::menu::DropdownMenu;
use gpui_kit::component::Sizable;
use gpui_kit::*;
use rust_i18n::t;

fn button(id: &'static str, icon: LucideIcon, key: &str, event: PublishEvent, on_event: &PublishAction) -> Button {
    let send = send(on_event, event);
    Button::new(id).outline().small().icon(icon.icon()).label(t!(key).to_string()).on_click(move |_, window, cx| send(window, cx))
}

fn top_bar(view: &ArrangeView<'_>, on_event: &PublishAction, theme: &ThemeTokens) -> Div {
    let back = Button::new(dev_ids::PUBLISH_BACK).ghost().small().icon(LucideIcon::ArrowLeft.icon()).named(t!("publish.back").to_string()).on_click({
        let send = send(on_event, PublishEvent::Close);
        move |_, window, cx| send(window, cx)
    });
    let art = Illustration::asset(PublishArt::of_template(view.template).path(), PublishArt::KIND).width(theme.publish_format_art_width);
    let title = div().flex_1().min_w_0().text_size(theme.font_size_lg).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).truncate().child(view.title.clone());
    let template_label = t!("publish.template_button", name = crate::ui::features::data::tr(&format!("publish.template.{}.name", view.template.key()))).to_string();
    let templates = Button::new(dev_ids::PUBLISH_TEMPLATES).outline().small().icon(LucideIcon::Palette.icon()).label(template_label).on_click({
        let send = send(on_event, PublishEvent::ToggleTemplates);
        move |_, window, cx| send(window, cx)
    });
    let meta = button(dev_ids::PUBLISH_META, LucideIcon::Sliders, "publish.metadata", PublishEvent::ToggleMeta, on_event);
    let spec = super::publish_menu(on_event, &view.releases);
    let publish = Button::new(dev_ids::PUBLISH_BUTTON).primary().small().icon(LucideIcon::Rocket.icon()).label(t!("publish.publish").to_string()).dropdown_caret(true);
    let publish = publish.dropdown_menu(move |menu, window, cx| render_menu(menu, &spec, window, cx));
    div().w_full().flex().items_center().gap(theme.control_gap).px(theme.panel_padding).py(theme.spacing_sm).border_b(theme.border_width_hairline).border_color(theme.border_subtle).bg(theme.bg_card).child(back).child(art).child(title).child(templates).child(meta).child(publish)
}

/// The changes since the last release, as a quiet line under the bar.
fn changes_line(view: &ArrangeView<'_>, theme: &ThemeTokens) -> Option<Div> {
    view.changes.as_ref().map(|words| div().px(theme.panel_padding).py(theme.spacing_2xs).text_size(theme.font_size_xs).text_color(theme.text_muted).bg(theme.bg_callout).child(words.clone()))
}

/// The whole Arrange screen.
pub(super) fn render_arrange(view: &ArrangeView<'_>, on_event: &PublishAction, theme: &ThemeTokens) -> AnyElement {
    let sheet = if view.templates_open {
        Some(super::templates::render_templates(view.template, on_event, theme))
    } else {
        view.meta.map(|meta| super::meta::render_meta(meta, on_event, theme))
    };
    let shelf = div().flex_none().w(theme.publish_shelf_width).h_full().border_r(theme.border_width_hairline).border_color(theme.border_subtle).child(super::shelf::render_shelf(&view.shelf, on_event, theme));
    let chain = div().flex_1().min_w_0().h_full().child(super::chain::render_chain(view, on_event, theme));
    let preview = div().flex_none().w(theme.publish_preview_width).h_full().border_l(theme.border_width_hairline).border_color(theme.border_subtle).child(super::preview::render_preview(view, on_event, theme));
    let panes = div().flex_1().min_h_0().w_full().flex().child(shelf).child(chain).child(preview);
    div().size_full().flex().flex_col().child(top_bar(view, on_event, theme)).children(changes_line(view, theme)).children(sheet).child(panes).into_any_element()
}
