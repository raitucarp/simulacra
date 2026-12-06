//! The template picker: an illustrated card per template, with what it is for; the chosen one
//! is marked.

use super::{send, PublishAction, PublishEvent};
use crate::domain::publish::TemplateKey;
use crate::theme::ThemeTokens;
use crate::ui::components::observed;
use crate::ui::dev_ids;
use crate::ui::features::data::tr;
use crate::ui::illustration::{Illustration, PublishArt};
use gpui_kit::*;

fn card(key: TemplateKey, chosen: bool, on_event: &PublishAction, theme: &ThemeTokens) -> impl IntoElement {
    let picture = Illustration::asset(PublishArt::of_template(key).path(), PublishArt::KIND).width(theme.publish_card_art_width);
    let name = div().text_size(theme.font_size_sm).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(tr(&format!("publish.template.{}.name", key.key())));
    let about = div().text_size(theme.font_size_xs).text_color(theme.text_muted).child(tr(&format!("publish.template.{}.about", key.key())));
    let border = if chosen { theme.accent_brand } else { theme.border_subtle };
    let pick = send(on_event, PublishEvent::Template(key));
    let body = div().id(dev_ids::item(dev_ids::PUBLISH_TEMPLATE, key.key())).p(theme.card_padding).rounded(theme.radius_md).bg(if chosen { theme.accent_brand_subtle } else { theme.bg_card }).border(theme.border_width_hairline).border_color(border).hover(|s| s.border_color(theme.accent_brand_border)).cursor_pointer().flex().flex_col().items_center().gap(theme.spacing_2xs).child(picture).child(name).child(about);
    observed(body.on_click(move |_, window, cx| pick(window, cx)).role(Role::Tab).aria_selected(chosen))
}

/// Every template, three to a row.
pub(super) fn render_templates(chosen: TemplateKey, on_event: &PublishAction, theme: &ThemeTokens) -> AnyElement {
    let cards = TemplateKey::ALL.iter().map(|key| card(*key, *key == chosen, on_event, theme));
    div().w_full().px(theme.panel_padding).py(theme.spacing_sm).bg(theme.bg_elevated).border_b(theme.border_width_hairline).border_color(theme.border_subtle).child(div().w_full().grid().grid_cols(6).gap(theme.control_gap).children(cards)).into_any_element()
}
