//! Styled text as one shaped piece (so it wraps as prose does): emphasis and links are
//! highlights, labels, code and key caps are boxes painted behind it, links answer clicks.

use super::boxes::{paint_boxes, BoxLook};
use super::ctx::BlockCtx;
use crate::docs::rich::BoxKind;
use crate::docs::{Rich, RichStyle};
use crate::theme::ThemeTokens;
use crate::ui::features::docs::actions::DocsAction;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use std::ops::Range;

const TEXT_ID: &str = "docs-text";
const WEB: [&str; 2] = ["https://", "http://"];

/// The highlight of a span.
fn highlight(style: &RichStyle, theme: &ThemeTokens) -> HighlightStyle {
    let line = theme.border_width_hairline;
    let color = match (style.link, style.boxed, style.bold) {
        (true, _, _) => Some(theme.link_text.into()),
        (false, Some(_), _) | (false, None, true) => Some(theme.text_primary.into()),
        _ => None,
    };
    let weight = match (style.boxed, style.bold) {
        (_, true) => Some(FontWeight::SEMIBOLD),
        (Some(BoxKind::Label), false) => Some(FontWeight::MEDIUM),
        _ => None,
    };
    HighlightStyle {
        color,
        font_weight: weight,
        font_style: style.italic.then_some(FontStyle::Italic),
        underline: (style.link && style.boxed.is_none()).then_some(UnderlineStyle { thickness: line, color: Some(theme.border_strong.into()), wavy: false }),
        strikethrough: style.strike.then_some(StrikethroughStyle { thickness: line, color: None }),
        ..HighlightStyle::default()
    }
}

/// `rich` shaped with its highlights, code and key caps in the mono face.
fn styled(rich: &Rich, theme: &ThemeTokens) -> StyledText {
    let highlights: Vec<(Range<usize>, HighlightStyle)> = rich.spans.iter().map(|span| (span.range.clone(), highlight(&span.style, theme))).collect();
    let mono = rich.boxes.iter().filter(|(_, kind)| *kind != BoxKind::Label);
    let families: Vec<(Range<usize>, SharedString)> = mono.map(|(range, _)| (range.clone(), theme.font_family_mono.clone().into())).collect();
    StyledText::new(rich.text.clone()).with_highlights(highlights).with_font_family_overrides(families)
}

/// `rich` at `size` (the color and line height are inherited).
pub(super) fn rich_text(rich: &Rich, size: Pixels, ctx: &BlockCtx<'_>) -> Div {
    let theme = ctx.theme;
    let base = div().min_w_0().text_size(size);
    if rich.spans.is_empty() && rich.links.is_empty() {
        return base.child(rich.text.clone());
    }
    let text = styled(rich, theme);
    let look = BoxLook::of(size, theme);
    let focused = rich.links.iter().find(|link| ctx.link_cursor == Some(link.number)).map(|link| link.range.clone());
    let layout = text.layout().clone();
    let (boxes, source) = (rich.boxes.clone(), rich.text.clone());
    let painter = canvas(|_, _, _| (), move |_, (), window, _| paint_boxes(&layout, &source, &boxes, focused.as_ref(), &look, window)).absolute().inset_0();
    base.relative().when(!rich.boxes.is_empty() || ctx.link_cursor.is_some(), |base| base.child(painter)).child(with_links(text, rich, ctx))
}

/// `text` with its links answering clicks; an address shows where it leads.
fn with_links(text: StyledText, rich: &Rich, ctx: &BlockCtx<'_>) -> AnyElement {
    if rich.links.is_empty() {
        return text.into_any_element();
    }
    let ranges: Vec<Range<usize>> = rich.links.iter().map(|link| link.range.clone()).collect();
    let numbers: Vec<usize> = rich.links.iter().map(|link| link.number).collect();
    let outside: Vec<(Range<usize>, String)> = rich.links.iter().filter(|link| WEB.iter().any(|web| link.href.starts_with(web))).map(|link| (link.range.clone(), link.href.clone())).collect();
    let send = ctx.send.clone();
    let text = InteractiveText::new(ctx.id(TEXT_ID), text).on_click(ranges, move |at, window, cx| send(DocsAction::FollowLink(numbers[at]), window, cx));
    if outside.is_empty() {
        return text.into_any_element();
    }
    text.tooltip(move |index, window, cx| {
        let (_, href) = outside.iter().find(|(range, _)| range.contains(&index))?;
        Some(Tooltip::new(href.clone()).build(window, cx))
    })
    .into_any_element()
}
