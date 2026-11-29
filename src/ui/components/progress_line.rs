//! A thin progress line: a track and a fill that springs to its new share.

use crate::theme::{Gradient, ThemeTokens};
use crate::ui::motion::spring_share;
use gpui_kit::*;

/// A full-width line `share` (0–1) full, in `fill`. `id` is unique among its siblings: the
/// line remembers the share it last showed. Set another size by chaining `.w(…)` and `.h(…)`.
pub fn progress_line(id: impl Into<ElementId>, share: f32, fill: Gradient, theme: &ThemeTokens) -> Div {
    let bar = div().h_full().rounded(theme.radius_full).bg(theme.gradient(fill));
    div()
        .w_full()
        .h(theme.journal_progress_height)
        .rounded(theme.radius_full)
        .bg(theme.border_subtle)
        .overflow_hidden()
        .child(spring_share(id, share, bar, |bar, share| bar.w(relative(share))))
}
