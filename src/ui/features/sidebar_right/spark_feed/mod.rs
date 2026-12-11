//! Scrollable random sparks (serendipitous thoughts) discovery feed.

mod item;
mod pick;
#[cfg(test)]
mod tests;

pub use pick::pick_sparks;

use super::section::{render_section_header, render_section_title};
use crate::domain::Post;
use crate::theme::ThemeTokens;
use crate::ui::icons::LucideIcon;
use crate::ui::molecules::post_item::PostLookup;
use gpui_kit::base::StyledExt;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;

/// Maximum number of recent posts scanned when resolving spark previews.
const MAX_GRAPH_SCAN_WINDOW: usize = 128;
/// Maximum number of thoughts rendered in the serendipitous discovery spark feed.
pub const MAX_SPARK_FEED_ITEMS: usize = 4;
const SPARK_SCROLL_ID: &str = "random-spark-scroll-feed";

/// Opens a spark's post (reveals it in the stream and the inspector).
pub type OpenSparkCallback = std::rc::Rc<dyn Fn(crate::domain::PostId, &mut Window, &mut App) + 'static>;

fn render_scroll_badge(theme: &ThemeTokens) -> Div {
    div()
        .flex()
        .items_center()
        .gap(theme.spacing_xs)
        .px(theme.spacing_xs_plus)
        .py(theme.spacing_2xs)
        .rounded(theme.radius_sm)
        .bg(theme.hover_bg)
        .border(theme.border_width_hairline)
        .border_color(theme.border)
        .font_family(theme.font_family_ui.clone())
        .text_size(theme.font_size_label)
        .font_medium()
        .text_color(theme.text_muted)
        .child(div().w(theme.icon_size_sm).h(theme.icon_size_sm).child(Icon::new(LucideIcon::Dices)))
        .child(t!("sidebar.scroll_badge").to_string())
}

fn render_feed_header(theme: &ThemeTokens) -> Div {
    let title = render_section_title(
        LucideIcon::Lightbulb,
        theme.accent_alt,
        t!("sidebar.sparks_feed_title").to_string(),
        theme,
    );
    render_section_header(title, render_scroll_badge(theme)).px(theme.panel_padding_compact)
}

/// Renders a scrollable feed of the first thoughts of `posts` (no network filter).
pub fn render_random_spark_feed(posts: &[Post], theme: &ThemeTokens) -> impl IntoElement {
    let bounded_lookup = &posts[..posts.len().min(MAX_GRAPH_SCAN_WINDOW)];
    // Instant reposts carry no thought of their own, so they never surface as sparks.
    let sparks: Vec<&Post> = posts.iter().filter(|post| !post.is_instant_repost()).take(MAX_SPARK_FEED_ITEMS).collect();
    render_random_spark_feed_with_lookup(&sparks, bounded_lookup, theme, None)
}

/// Renders the scrollable feed of `sparks` (see [`pick_sparks`]) using an O(1) `PostLookup`;
/// `on_open` makes each card open its post.
pub fn render_random_spark_feed_with_lookup<L: PostLookup>(
    sparks: &[&Post],
    lookup: L,
    theme: &ThemeTokens,
    on_open: Option<OpenSparkCallback>,
) -> Div {
    let spark_elements: Vec<AnyElement> = sparks.iter().map(|post| item::render_spark_item(post, lookup, theme, on_open.clone())).collect();

    div()
        .w_full()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .gap(theme.stack_gap)
        .child(render_feed_header(theme))
        .child(
            div()
                .id(SPARK_SCROLL_ID)
                .w_full()
                .flex_1()
                .min_h_0()
                .overflow_y_scrollbar()
                .px(theme.panel_padding_compact)
                .flex()
                .flex_col()
                .gap(theme.spacing_sm)
                .children(spark_elements),
        )
}
