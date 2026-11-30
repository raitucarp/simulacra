//! The version in use, where the site offers downloads.

use super::ctx::BlockCtx;
use crate::theme::Gradient;
use crate::ui::illustration::{GuidePose, Illustration};
use gpui_kit::component::button::Button;
use gpui_kit::*;
use rust_i18n::t;

const VERSION: &str = env!("CARGO_PKG_VERSION");
const NEWEST_ID: &str = "docs-newest-version";
/// Where the newest version and its downloads are.
const NEWEST_URL: &str = "https://github.com/raitucarp/simulacra/releases/latest";

/// "You have Simulacra 0.3.0", and where to look for a newer one.
pub(super) fn version(ctx: &BlockCtx<'_>) -> Div {
    let theme = ctx.theme;
    let have = div().font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(t!("docs.version.have", version = VERSION).to_string());
    let hint = div().text_size(theme.font_size_sm).text_color(theme.text_muted).child(t!("docs.version.hint").to_string());
    let newest = Button::new(ctx.id(NEWEST_ID)).label(t!("docs.version.check").to_string()).on_click(|_, _, cx| cx.open_url(NEWEST_URL));
    div()
        .w_full()
        .p(theme.card_padding)
        .flex()
        .flex_wrap()
        .items_center()
        .gap(theme.spacing_md)
        .rounded(theme.radius_lg)
        .border(theme.border_width_hairline)
        .border_color(theme.border_subtle)
        .bg(theme.gradient(Gradient::Hero))
        .child(Illustration::guide(GuidePose::Cheer).height(theme.docs_card_art_height))
        .child(div().flex_1().min_w_0().flex().flex_col().gap(theme.spacing_2xs).child(have).child(hint))
        .child(newest)
}
