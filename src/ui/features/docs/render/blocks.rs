//! Drawing a block: the simple ones here, the rest in the modules beside.

use super::ctx::BlockCtx;
use super::text::rich_text;
use super::{callout, cards, figure, files, table, version};
use crate::docs::{Block, ListItem, Rich};
use crate::theme::ThemeTokens;
use crate::ui::features::post::render_code_block;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::Icon;
use gpui_kit::*;

const HEADING_ID: &str = "docs-heading";
const BULLET: &str = "•";
/// Keeps the ids of code blocks in different rows apart.
const CODE_IDS_PER_ROW: usize = 1000;

/// Running text: the reading face, color and leading.
pub(super) fn prose(theme: &ThemeTokens) -> Div {
    div().font_family(theme.font_family_body.clone()).text_color(theme.text_secondary).line_height(relative(theme.line_height_reading))
}

/// A paragraph.
pub(super) fn paragraph(text: &Rich, ctx: &BlockCtx<'_>) -> Div {
    prose(ctx.theme).w_full().child(rich_text(text, ctx.theme.font_size_md, ctx))
}

/// A heading, announced as one of its level.
pub(super) fn heading(level: u8, text: &Rich, ctx: &BlockCtx<'_>) -> Stateful<Div> {
    let theme = ctx.theme;
    let size = match level {
        0 | 1 => theme.font_size_xl,
        2 => theme.font_size_lg,
        3 => theme.font_size_md,
        _ => theme.font_size_base,
    };
    div()
        .id(ctx.id(HEADING_ID))
        .role(Role::Heading)
        .aria_level(usize::from(level))
        .aria_label(text.plain())
        .w_full()
        .font_family(theme.font_family_display.clone())
        .font_weight(FontWeight::BOLD)
        .text_color(theme.text_primary)
        .child(rich_text(text, size, ctx))
}

/// Blocks one under another.
pub(super) fn stack(blocks: &[Block], ctx: &BlockCtx<'_>) -> Div {
    div().w_full().min_w_0().flex().flex_col().gap(ctx.theme.spacing_sm).children(blocks.iter().map(|block| block_element(block, ctx)))
}

/// Any block, whole: tabs and accordions inside another block show every part.
pub(super) fn block_element(block: &Block, ctx: &BlockCtx<'_>) -> AnyElement {
    let theme = ctx.theme;
    match block {
        Block::Heading { level, text, .. } => heading(*level, text, ctx).into_any_element(),
        Block::Paragraph(text) => paragraph(text, ctx).into_any_element(),
        Block::List { ordered, items } => list(*ordered, items, ctx).into_any_element(),
        Block::Quote(blocks) => quote(blocks, ctx).into_any_element(),
        Block::Table(table) => table::whole(table, ctx).into_any_element(),
        Block::Code { lang, code } => render_code_block(ctx.row * CODE_IDS_PER_ROW + ctx.number(), lang.as_deref(), code, theme),
        Block::Image { src, alt } => figure::image(src, alt, ctx).into_any_element(),
        Block::Rule => div().w_full().border_t(theme.border_width_hairline).border_color(theme.border).into_any_element(),
        Block::Callout { kind, title, blocks } => callout::callout(*kind, title.as_deref(), blocks, ctx).into_any_element(),
        Block::Steps(steps) => div().flex().flex_col().gap(theme.spacing_sm).children(steps.iter().enumerate().map(|(at, blocks)| numbered(at + 1, stack(blocks, ctx), theme))).into_any_element(),
        Block::Version => version::version(ctx).into_any_element(),
        Block::Cards { title, cards: list } => cards::titled(title.as_deref(), list, ctx).into_any_element(),
        Block::Tabs(panels) | Block::Accordions(panels) => labelled(panels, ctx).into_any_element(),
        Block::Files(nodes) => files::files(nodes, theme).into_any_element(),
        Block::Screenshot(shot) => figure::screenshot(shot, ctx).into_any_element(),
        Block::ScreenshotGrid { cols, shots } => figure::grid(*cols, shots, ctx).into_any_element(),
        Block::Illustration { key, alt, caption } => figure::illustration(key, alt, caption.as_deref(), ctx).into_any_element(),
    }
}

/// Every panel under its label.
fn labelled(panels: &[(String, Vec<Block>)], ctx: &BlockCtx<'_>) -> Div {
    let theme = ctx.theme;
    let panel = |(label, blocks): &(String, Vec<Block>)| {
        let label = div().text_size(theme.font_size_sm).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(label.clone());
        div().flex().flex_col().gap(theme.spacing_xs).child(label).child(stack(blocks, ctx))
    };
    div().w_full().flex().flex_col().gap(theme.spacing_sm).children(panels.iter().map(panel))
}

fn numbered(number: usize, content: Div, theme: &ThemeTokens) -> Div {
    div().flex().gap(theme.spacing_sm).child(div().flex_none().text_size(theme.font_size_md).text_color(theme.text_muted).child(format!("{number}."))).child(content.flex_1())
}

/// A bullet, a number or a task box in the margin of each item.
fn list(ordered: Option<usize>, items: &[ListItem], ctx: &BlockCtx<'_>) -> Div {
    let theme = ctx.theme;
    let rows = items.iter().enumerate().map(|(at, item)| {
        let marker = match (item.task, ordered) {
            (Some(done), _) => task_box(done, theme).into_any_element(),
            (None, Some(first)) => div().child(format!("{}.", first + at)).into_any_element(),
            (None, None) => div().child(BULLET).into_any_element(),
        };
        let margin = prose(theme).flex_none().w(theme.docs_list_marker_width).text_size(theme.font_size_md).text_color(theme.text_muted).child(marker);
        div().flex().items_start().child(margin).child(stack(&item.blocks, ctx).flex_1())
    });
    div().w_full().flex().flex_col().gap(theme.spacing_xs).children(rows)
}

fn task_box(done: bool, theme: &ThemeTokens) -> Div {
    let icon = done.then(|| Icon::new(LucideIcon::Check).size(theme.icon_size_xs).text_color(theme.accent_brand_text));
    div().size(theme.todo_box_size).mt(theme.spacing_xs).flex().items_center().justify_center().rounded(theme.radius_xs).border(theme.border_width_hairline).border_color(theme.border_strong).children(icon)
}

fn quote(blocks: &[Block], ctx: &BlockCtx<'_>) -> Div {
    let theme = ctx.theme;
    stack(blocks, ctx).pl(theme.spacing_md).border_l(theme.border_width_threadline).border_color(theme.border_strong).italic()
}
