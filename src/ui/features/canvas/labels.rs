//! Words over the painted board: each group's name at its top-left corner and each
//! connection's chip (its type icon and label) halfway along it. Connections with a "why"
//! note show a small note mark on their chip.

use super::link_geometry::midpoint;
use super::panel::CanvasPanel;
use crate::domain::canvas::Connection;
use crate::theme::ThemeTokens;
use crate::ui::features::mind_graph::viewport::Frame;
use crate::ui::icons::LucideIcon;
use crate::ui::illustration::{Illustration, LinkArt};
use gpui_kit::component::Icon;
use gpui_kit::*;

/// The words a connection's chip shows: its label, or its type's name.
pub(super) fn link_words(link: &Connection) -> String {
    if link.label.is_empty() {
        crate::ui::features::data::tr(&format!("canvas.link.kind.{}", link.kind.key()))
    } else {
        link.label.clone()
    }
}

fn chip(link: &Connection, (x, y): (f32, f32), selected: bool, theme: &ThemeTokens) -> Div {
    let icon = Illustration::asset(LinkArt::of(link.kind).path(), LinkArt::KIND).width(theme.canvas_link_icon_size / 2.0);
    let why = link.why.as_ref().map(|_| Icon::new(LucideIcon::StickyNote).size(theme.icon_size_xs));
    let edge = if selected { theme.accent_brand } else { theme.border };
    div()
        .absolute()
        .left(px(x))
        .top(px(y))
        .flex()
        .items_center()
        .gap(theme.spacing_xs)
        .px(theme.spacing_xs)
        .rounded(theme.radius_full)
        .bg(theme.bg_card)
        .border(theme.border_width_hairline)
        .border_color(edge)
        .text_size(theme.font_size_micro)
        .text_color(theme.text_secondary)
        .child(icon)
        .child(link_words(link))
        .children(why)
}

impl CanvasPanel {
    /// The chips of the connections whose middle is inside `frame` (detail permitting).
    pub(super) fn render_link_labels(&self, frame: &Frame) -> Vec<Div> {
        if self.view.zoom < crate::domain::canvas::lod::BLOCK_BELOW {
            return Vec::new();
        }
        self.all_links()
            .iter()
            .filter_map(|link| {
                let (mx, my) = midpoint(&self.link_points(link, frame)?);
                let inside = mx >= frame.x && my >= frame.y && mx <= frame.x + frame.width && my <= frame.y + frame.height;
                inside.then(|| chip(link, (mx - frame.x, my - frame.y), self.link == Some(link.id), &self.theme))
            })
            .collect()
    }

    /// The names of the groups, above their top-left corners.
    pub(super) fn render_group_labels(&self, frame: &Frame) -> Vec<Div> {
        let Some(spec) = self.spec() else { return Vec::new() };
        let theme = &self.theme;
        spec.groups
            .iter()
            .map(|group| {
                let (x, y, _, _) = super::board::screen_rect(self.view, frame, &group.rect);
                div().absolute().left(px(x - frame.x) + theme.spacing_sm).top(px(y - frame.y) + theme.spacing_xs).text_size(theme.font_size_sm).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_secondary).child(group.label.clone())
            })
            .collect()
    }
}
