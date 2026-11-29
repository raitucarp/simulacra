//! [`GuideCard`]: "How this works" on top of a screen. An illustration, a title and the points,
//! each beside the icon of its control; "Got it", the cross and Escape put it away.

use super::screen::GuideScreen;
use crate::theme::{Gradient, ThemeTokens};
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use crate::ui::motion::{scale_in, MotionExt, Speed};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use rust_i18n::t;
use std::rc::Rc;

const CARD_ID: &str = dev_ids::GUIDE_CARD;
const GOT_IT_ID: &str = dev_ids::GUIDE_GOT_IT;
const CLOSE_ID: &str = dev_ids::GUIDE_CLOSE;
const ESCAPE_KEY: &str = "escape";

/// A no-argument callback.
pub type GuideAction = Rc<dyn Fn(&mut Window, &mut App)>;

/// The guide of one screen.
#[derive(IntoElement)]
pub struct GuideCard {
    screen: GuideScreen,
    /// Little room: the illustration is left out.
    compact: bool,
    focus: FocusHandle,
    on_dismiss: GuideAction,
    theme: ThemeTokens,
}

impl GuideCard {
    pub fn new(screen: GuideScreen, compact: bool, focus: FocusHandle, on_dismiss: GuideAction, theme: &ThemeTokens) -> Self {
        Self { screen, compact, focus, on_dismiss, theme: theme.clone() }
    }

    /// The illustration on a tinted backdrop.
    fn art(&self) -> Div {
        let theme = &self.theme;
        let art = self.screen.art().illustration(theme.guide_card_art_height);
        div()
            .flex_none()
            .self_stretch()
            .flex()
            .items_center()
            .justify_center()
            .p(theme.spacing_sm)
            .rounded(theme.radius_md)
            .bg(theme.gradient(Gradient::Backdrop))
            .child(scale_in(self.screen.key(), art, Speed::Slow))
    }

    /// "How this works", the screen's title, and the cross.
    fn heading(&self) -> Div {
        let theme = &self.theme;
        let close = self.on_dismiss.clone();
        let eyebrow = div().text_size(theme.font_size_2xs).font_weight(FontWeight::SEMIBOLD).text_color(theme.accent_brand_text).child(t!("guides.card.heading").to_string());
        let title = div().font_family(theme.font_family_display.clone()).text_size(theme.font_size_md).font_weight(FontWeight::BOLD).text_color(theme.text_primary).child(self.screen.title());
        let cross = Button::new(CLOSE_ID)
            .ghost()
            .xsmall()
            .icon(Icon::new(LucideIcon::X).size(theme.icon_size_md))
            .accessibility_label(t!("guides.card.hide").to_string())
            .tooltip(t!("guides.card.hide").to_string())
            .on_click(move |_, window, cx| close(window, cx));
        div().flex().items_start().gap(theme.control_gap).child(div().flex_1().min_w_0().flex().flex_col().child(eyebrow).child(title)).child(cross)
    }

    /// The points, side by side where there is room.
    fn points(&self) -> Div {
        let theme = &self.theme;
        let points = self.screen.points().into_iter().enumerate().map(|(index, (icon, text))| point(icon, text, theme).stagger_in(("guide-point", index), index, theme));
        div().flex().flex_wrap().gap_x(theme.section_gap).gap_y(theme.spacing_sm).children(points)
    }

    fn footer(&self) -> Div {
        let theme = &self.theme;
        let got_it = self.on_dismiss.clone();
        let hint = div().flex_1().min_w_0().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(t!("guides.card.again").to_string());
        let button = Button::new(GOT_IT_ID).primary().small().icon(Icon::new(LucideIcon::Check)).label(t!("guides.card.got_it").to_string()).on_click(move |_, window, cx| got_it(window, cx));
        div().flex().items_center().gap(theme.control_gap).child(hint).child(button)
    }
}

/// One point: the control's icon in a tinted square, and what it does.
fn point(icon: LucideIcon, text: String, theme: &ThemeTokens) -> Div {
    let badge = div()
        .flex_none()
        .size(theme.guide_point_icon_size)
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme.radius_sm)
        .bg(theme.accent_brand_subtle)
        .text_color(theme.accent_brand_text)
        .child(Icon::new(icon).size(theme.icon_size_md));
    let text = div().flex_1().min_w_0().text_size(theme.font_size_sm).line_height(relative(theme.line_height_body)).text_color(theme.text_secondary).child(text);
    div().flex_1().min_w(theme.guide_point_min_width).flex().items_start().gap(theme.spacing_sm).child(badge).child(text)
}

impl RenderOnce for GuideCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let theme = &self.theme;
        let escape = self.on_dismiss.clone();
        let body = div().flex_1().min_w_0().flex().flex_col().gap(theme.stack_gap).child(self.heading()).child(self.points()).child(self.footer());
        let card = div()
            .dev_id(CARD_ID)
            .role(Role::Note)
            .aria_label(self.screen.title())
            .aria_description(self.screen.points().into_iter().map(|(_, text)| text).collect::<Vec<_>>().join(" "))
            .track_focus(&self.focus)
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == ESCAPE_KEY {
                    cx.stop_propagation();
                    escape(window, cx);
                }
            })
            .flex()
            .gap(theme.section_gap)
            .p(theme.card_padding)
            .rounded(theme.radius_lg)
            .border(theme.border_width_hairline)
            .border_color(theme.accent_brand_border)
            .bg(theme.gradient(Gradient::Sheen))
            .when(!self.compact, |card| card.child(self.art()))
            .child(body);
        div().flex_none().w_full().px(theme.panel_padding).pt(theme.panel_padding_compact).pb(theme.spacing_xs).child(card).slide_up(self.screen.key(), theme)
    }
}
