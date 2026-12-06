//! "How this works" for the studio: its picture, title and points (the Text studio guide), put
//! away for good with "Got it" like every screen's guide.

use super::{send, tr, StudioEvent, StudioView};
use crate::theme::Gradient;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::features::guides::GuideScreen;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;

const SCREEN: GuideScreen = GuideScreen::TextStudio;

fn point(icon: LucideIcon, text: String, view: &StudioView) -> Div {
    let theme = &view.theme;
    let badge = div().flex_none().size(theme.guide_point_icon_size).flex().items_center().justify_center().rounded(theme.radius_sm).bg(theme.accent_brand_subtle).text_color(theme.accent_brand_text).child(Icon::new(icon).size(theme.icon_size_sm));
    div().flex().items_start().gap(theme.spacing_sm).child(badge).child(div().flex_1().min_w_0().text_size(theme.font_size_xs).text_color(theme.text_secondary).child(text))
}

/// The card, on top of the Modifiers tab until dismissed.
pub(super) fn guide_card(view: &StudioView) -> impl IntoElement {
    let theme = &view.theme;
    let art = div().flex().justify_center().p(theme.spacing_sm).rounded(theme.radius_md).bg(theme.gradient(Gradient::Backdrop)).child(SCREEN.art().illustration(theme.guide_card_art_height));
    let title = div().font_family(theme.font_family_display.clone()).text_size(theme.font_size_sm).font_weight(FontWeight::BOLD).text_color(theme.text_primary).child(SCREEN.title());
    let points = SCREEN.points().into_iter().map(|(icon, text)| point(icon, text, view));
    let got_it = Button::new(dev_ids::item(dev_ids::STUDIO_GUIDE, "got-it")).primary().xsmall().icon(Icon::new(LucideIcon::Check)).label(tr("guides.card.got_it")).on_click(send(&view.on_event, StudioEvent::DismissGuide));
    div()
        .dev_id(dev_ids::STUDIO_GUIDE)
        .flex()
        .flex_col()
        .gap(theme.spacing_sm)
        .p(theme.card_padding)
        .rounded(theme.radius_lg)
        .border(theme.border_width_hairline)
        .border_color(theme.accent_brand_border)
        .bg(theme.gradient(Gradient::Sheen))
        .child(art)
        .child(title)
        .children(points)
        .child(div().flex().justify_end().child(got_it))
}
