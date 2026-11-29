//! [`coach_mark`]: the small "?" next to a control and the illustrated mini-guide it opens.
//! The "?" is an ordinary button (Tab reaches it, Enter or Space opens it); the open popover
//! takes the keyboard, and Escape, "Got it" or a click elsewhere gives it back.

use super::coach::CoachMark;
use super::visible::guides_visible;
use crate::theme::{Gradient, ThemeTokens};
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use crate::ui::motion::{MotionExt, Speed};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::popover::{Popover, PopoverState};
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;
use rust_i18n::t;

const POPOVER_PREFIX: &str = "coach-popover-";
const CONTENT_ID: &str = dev_ids::COACH_POPOVER;
const GOT_IT_ID: &str = dev_ids::COACH_GOT_IT;

/// The "?" of one control.
#[derive(IntoElement)]
pub struct CoachButton {
    mark: CoachMark,
    theme: ThemeTokens,
}

/// The "?" explaining `mark` (nothing while guides are switched off).
pub fn coach_mark(mark: CoachMark, theme: &ThemeTokens) -> Option<CoachButton> {
    guides_visible().then(|| CoachButton { mark, theme: theme.clone() })
}

/// What it is for, or how to try it, beside an icon.
fn line(icon: LucideIcon, text: String, theme: &ThemeTokens) -> Div {
    div()
        .flex()
        .items_start()
        .gap(theme.inline_gap)
        .child(div().flex_none().text_color(theme.accent_brand_text).child(Icon::new(icon).size(theme.icon_size_lg)))
        .child(div().flex_1().min_w_0().text_size(theme.font_size_sm).line_height(relative(theme.line_height_body)).text_color(theme.text_secondary).child(text))
}

fn content(mark: CoachMark, theme: &ThemeTokens, cx: &mut Context<PopoverState>) -> impl IntoElement {
    let art = div()
        .w_full()
        .flex()
        .justify_center()
        .py(theme.spacing_sm)
        .rounded(theme.radius_md)
        .bg(theme.gradient(Gradient::Backdrop))
        .child(mark.art().illustration(theme.coach_art_height));
    let title = div().font_family(theme.font_family_display.clone()).text_size(theme.font_size_md).font_weight(FontWeight::BOLD).text_color(theme.text_primary).child(mark.title());
    let got_it = Button::new(GOT_IT_ID).primary().small().label(t!("guides.card.got_it").to_string()).on_click(cx.listener(|_, _, _, cx| cx.emit(DismissEvent)));
    let body = div()
        .w(theme.coach_popover_width)
        .flex()
        .flex_col()
        .gap(theme.stack_gap)
        .child(art)
        .child(title)
        .child(line(LucideIcon::Info, mark.what(), theme))
        .child(line(LucideIcon::Lightbulb, mark.how(), theme))
        .child(div().flex().justify_end().child(got_it));
    div().id(CONTENT_ID).role(Role::Group).aria_label(mark.title()).child(body).fade_in(mark.key(), Speed::Fast)
}

impl RenderOnce for CoachButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { mark, theme } = self;
        let label = t!("guides.coach.about", topic = mark.title()).to_string();
        let trigger = Button::new(SharedString::from(format!("{}{}", dev_ids::COACH_MARK, mark.key())))
            .ghost()
            .xsmall()
            .icon(Icon::new(LucideIcon::HelpCircle).size(theme.icon_size_md).text_color(theme.text_muted))
            .accessibility_label(label.clone())
            .tooltip(label);
        Popover::new(SharedString::from(format!("{POPOVER_PREFIX}{}", mark.key()))).anchor(Anchor::TopLeft).trigger(trigger).content(move |_, _, cx| content(mark, &theme, cx))
    }
}
