//! Captures of the app (the twin of the theme in use, opened larger on click), their grids and
//! the illustrations of the active pack.

use super::ctx::BlockCtx;
use crate::docs::bundle::{shot_asset, shot_of_src, shots, ShotInfo};
use crate::docs::{Shot, ShotSize};
use crate::theme::ThemeTokens;
use crate::ui::features::docs::actions::DocsAction;
use crate::ui::illustration::{Illustration, IllustrationKind, ILLUSTRATION_EXT, ILLUSTRATION_ROOT};
use gpui_kit::*;

const SHOT_ID: &str = "docs-shot";
/// Widths in pixels below which a capture without a size is a panel, or a single control.
const PANEL_BELOW: u32 = 700;
const CONTROL_BELOW: u32 = 420;

/// The size a capture is drawn at: the one written, or the one its width suggests.
fn size_of(shot: &Shot, info: ShotInfo) -> ShotSize {
    shot.size.unwrap_or(match info.width {
        width if width < CONTROL_BELOW => ShotSize::Small,
        width if width < PANEL_BELOW => ShotSize::Medium,
        _ => ShotSize::Full,
    })
}

/// The widest a capture is drawn: its size's width, never beyond its own pixels.
fn max_width(size: ShotSize, info: ShotInfo, theme: &ThemeTokens) -> Pixels {
    let own = px(info.width as f32);
    match size {
        ShotSize::Full => own,
        ShotSize::Medium => own.min(theme.docs_shot_medium_width),
        ShotSize::Small => own.min(theme.docs_shot_small_width),
    }
}

fn caption(text: &str, theme: &ThemeTokens) -> Div {
    div().text_size(theme.font_size_xs).line_height(relative(theme.line_height_body)).text_color(theme.text_muted).child(text.to_string())
}

/// What an image shows, where it cannot be.
fn missing(alt: &str, theme: &ThemeTokens) -> Div {
    div().w_full().p(theme.card_padding).rounded(theme.radius_md).border(theme.border_width_hairline).border_color(theme.border_subtle).bg(theme.bg_card).child(caption(alt, theme))
}

/// An image: a capture named by its address on the site, else the words for it.
pub(super) fn image(src: &str, alt: &str, ctx: &BlockCtx<'_>) -> Div {
    match shot_of_src(src) {
        Some(id) => screenshot(&Shot { id: id.to_string(), alt: alt.to_string(), caption: None, size: None }, ctx),
        None => missing(alt, ctx.theme),
    }
}

/// A capture and its caption.
pub(super) fn screenshot(shot: &Shot, ctx: &BlockCtx<'_>) -> Div {
    let theme = ctx.theme;
    let figure = div().min_w_0().flex().flex_col().gap(theme.spacing_xs);
    let Some((info, asset)) = shots().get(&shot.id).copied().zip(shot_asset(&shot.id, ctx.is_dark())) else {
        return figure.child(missing(&shot.alt, theme));
    };
    let (send, id, alt) = (ctx.send.clone(), shot.id.clone(), shot.alt.clone());
    let image = div().w_full().aspect_ratio(info.width as f32 / info.height.max(1) as f32).child(img(SharedString::from(asset)).size_full());
    let frame = div()
        .id(ctx.id(SHOT_ID))
        .role(Role::Image)
        .aria_label(shot.alt.clone())
        .w_full()
        .rounded(theme.radius_md)
        .border(theme.border_width_hairline)
        .border_color(theme.border)
        .bg(theme.bg_card)
        .overflow_hidden()
        .cursor_pointer()
        .on_click(move |_, window, cx| send(DocsAction::Zoom { id: id.clone(), alt: alt.clone() }, window, cx))
        .child(image);
    figure.w_full().max_w(max_width(size_of(shot, info), info, theme)).child(frame).children(shot.caption.as_deref().map(|text| caption(text, theme)))
}

/// Captures side by side (one column on a narrow screen).
pub(super) fn grid(cols: usize, shots: &[Shot], ctx: &BlockCtx<'_>) -> Div {
    let columns = if ctx.compact { 1 } else { cols.min(shots.len()).max(1) as u16 };
    div().w_full().grid().grid_cols(columns).gap(ctx.theme.spacing_md).children(shots.iter().map(|shot| screenshot(shot, ctx)))
}

/// The picture called `key` in the active pack, `height` high.
pub(super) fn art(key: &str, height: Pixels) -> Illustration {
    Illustration::asset(format!("{ILLUSTRATION_ROOT}/{key}.{ILLUSTRATION_EXT}"), IllustrationKind::of_key(key)).height(height)
}

/// An illustration of the active pack.
pub(super) fn illustration(key: &str, alt: &str, text: Option<&str>, ctx: &BlockCtx<'_>) -> Div {
    let theme = ctx.theme;
    let frame = div().id(ctx.id(SHOT_ID)).role(Role::Image).aria_label(alt.to_string()).child(art(key, theme.docs_art_height));
    div().w_full().flex().flex_col().items_center().gap(theme.spacing_xs).child(frame).children(text.map(|text| caption(text, theme)))
}
