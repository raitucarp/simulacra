//! The panel preview: one compact card per member in a wrapping row; the selected card is
//! outlined and the tweak chips act on it.

use super::labels::tr;
use super::model::{ConjureEvent, ConjureSheet};
use super::preview::identity;
use super::sheet::{send, ConjureAction};
use crate::state::forge::conjure::AgentSpec;
use crate::theme::ThemeTokens;
use crate::ui::dev_ids;
use gpui_kit::*;

/// Lines of the essence a card shows.
const ESSENCE_LINES: usize = 4;

fn card(index: usize, spec: &AgentSpec, sheet: &ConjureSheet, on_event: &ConjureAction, theme: &ThemeTokens) -> Stateful<Div> {
    let selected = sheet.selected == index;
    let changed: &[String] = if selected { &sheet.changed } else { &[] };
    let select = send(on_event, ConjureEvent::SelectCard(index));
    let hover = theme.hover_bg;
    let border = if selected { theme.accent_brand } else { theme.border_subtle };
    let card = div()
        .id(dev_ids::item(dev_ids::CONJURE_PANEL_CARD, &index.to_string()))
        .w(theme.conjure_card_width)
        .p(theme.spacing_sm)
        .flex()
        .flex_col()
        .gap(theme.spacing_xs)
        .rounded(theme.radius_md)
        .bg(theme.bg_app)
        .border(theme.border_width_hairline)
        .border_color(border)
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .on_click(move |_, window, cx| select(window, cx))
        .child(identity(spec, theme.conjure_card_avatar_size, changed, theme))
        .child(div().text_size(theme.font_size_2xs).text_color(theme.text_secondary).line_clamp(ESSENCE_LINES).child(spec.essence.clone()));
    card
}

/// The row of member cards.
pub(super) fn render_panel(sheet: &ConjureSheet, on_event: &ConjureAction, theme: &ThemeTokens) -> Div {
    let cards = sheet.panel.iter().enumerate().map(|(index, spec)| card(index, spec, sheet, on_event, theme));
    let hint = div().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(tr("panel_hint"));
    div().flex().flex_col().gap(theme.spacing_xs).child(div().flex().flex_wrap().gap(theme.spacing_sm).children(cards)).child(hint)
}
