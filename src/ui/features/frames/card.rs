//! A frame on the timeline: under its question, a small picture of the tool's shape, the
//! tool's name, how many pieces it holds (they stay collapsed under it) and "Open board".

use super::{labels, send, FrameEvent};
use crate::domain::Post;
use crate::theme::ThemeTokens;
use crate::ui::dev_ids;
use crate::ui::features::data::{tr, DataAction};
use crate::ui::icons::LucideIcon;
use gpui_kit::component::button::Button;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;

/// The strip of the frame `post` holding `pieces` pieces (`None` for any other post); the
/// button shows when the card can open boards.
pub fn frame_card(post: &Post, pieces: usize, on_event: Option<&DataAction>, theme: &ThemeTokens) -> Option<Div> {
    let tool = post.kind.frame()?.tool;
    let picture = div().flex_none().child(super::art::tool_picture(tool, theme.frame_preview_art_width));
    let name = div().text_size(theme.font_size_xs).font_weight(FontWeight::SEMIBOLD).text_color(theme.accent_brand_text).child(labels::tool_name(tool));
    let count = div().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(labels::piece_count(pieces));
    let open = on_event.map(|on_event| {
        let id = dev_ids::item(dev_ids::FRAME_CARD_OPEN, post.id.as_str());
        Button::new(id).outline().small().icon(Icon::new(LucideIcon::LayoutGrid)).label(tr("frames.card.open")).on_click(send(on_event, FrameEvent::Open(post.id.clone())))
    });
    let words = div().flex_1().min_w_0().flex().flex_col().gap(theme.spacing_3xs).child(name).child(count).child(div().flex().pt(theme.spacing_2xs).children(open));
    Some(
        div()
            .w_full()
            .p(theme.spacing_sm)
            .rounded(theme.radius_md)
            .bg(theme.bg_callout)
            .border(theme.border_width_hairline)
            .border_color(theme.border_subtle)
            .flex()
            .items_center()
            .gap(theme.control_gap)
            .child(picture)
            .child(words),
    )
}
