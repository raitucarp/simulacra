//! The metadata sheet: title, subtitle, author line, language, licence and the cover picture.

use crate::ui::components::NamedButton;
use super::{send, MetaInputs, PublishAction, PublishEvent};
use crate::ui::components::DevId;
use crate::theme::ThemeTokens;
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::component::Sizable;
use gpui_kit::*;
use rust_i18n::t;

fn field(key: &str, input: &Entity<InputState>, theme: &ThemeTokens) -> Div {
    let label = div().text_size(theme.font_size_2xs).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_secondary).child(t!(key).to_string());
    div().flex().flex_col().gap(theme.spacing_3xs).child(label).child(Input::new(input).small())
}

fn cover(meta: &MetaInputs, on_event: &PublishAction, theme: &ThemeTokens) -> Div {
    let label = div().text_size(theme.font_size_2xs).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_secondary).child(t!("publish.meta.cover").to_string());
    let name = meta.cover.as_ref().map_or_else(|| t!("publish.meta.no_cover").to_string(), |path| std::path::Path::new(path).file_name().map_or_else(|| path.clone(), |n| n.to_string_lossy().into_owned()));
    let pick = Button::new(dev_ids::PUBLISH_META_COVER).outline().small().icon(LucideIcon::ImagePlus.icon()).label(t!("publish.meta.pick_cover").to_string()).on_click({
        let send = send(on_event, PublishEvent::PickCover);
        move |_, window, cx| send(window, cx)
    });
    let clear = meta.cover.is_some().then(|| Button::new("publish-meta-cover-clear").ghost().small().icon(LucideIcon::X.icon()).named(t!("a11y.remove").to_string()).on_click({
        let send = send(on_event, PublishEvent::ClearCover);
        move |_, window, cx| send(window, cx)
    }));
    let row = div().flex().items_center().gap(theme.inline_gap).child(div().flex_1().min_w_0().truncate().text_size(theme.font_size_xs).text_color(theme.text_muted).child(name)).child(pick).children(clear);
    div().flex().flex_col().gap(theme.spacing_3xs).child(label).child(row)
}

/// The sheet under the top bar, two fields to a row.
pub(super) fn render_meta(meta: &MetaInputs, on_event: &PublishAction, theme: &ThemeTokens) -> AnyElement {
    let grid = div().w_full().grid().grid_cols(3).gap(theme.control_gap)
        .child(field("publish.meta.title", &meta.title, theme))
        .child(field("publish.meta.subtitle", &meta.subtitle, theme))
        .child(field("publish.meta.author", &meta.author, theme))
        .child(field("publish.meta.language", &meta.language, theme))
        .child(field("publish.meta.licence", &meta.licence, theme))
        .child(cover(meta, on_event, theme));
    let save = Button::new(dev_ids::PUBLISH_META_SAVE).primary().small().label(t!("publish.meta.save").to_string()).on_click({
        let send = send(on_event, PublishEvent::SaveMeta);
        move |_, window, cx| send(window, cx)
    });
    let cancel = Button::new("publish-meta-cancel").ghost().small().label(t!("publish.meta.cancel").to_string()).on_click({
        let send = send(on_event, PublishEvent::ToggleMeta);
        move |_, window, cx| send(window, cx)
    });
    let actions = div().flex().justify_end().gap(theme.control_gap).child(cancel).child(save);
    div().dev_id(dev_ids::PUBLISH_META_SHEET).w_full().px(theme.panel_padding).py(theme.spacing_sm).bg(theme.bg_elevated).border_b(theme.border_width_hairline).border_color(theme.border_subtle).flex().flex_col().gap(theme.spacing_sm).child(grid).child(actions).into_any_element()
}
