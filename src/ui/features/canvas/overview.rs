//! Seeing the whole board: the minimap in the corner (every group and card, and the part on
//! screen; a click moves there) and the outline of groups (nested; a click zooms to one).

use super::board::{centred_on, visible};
use super::panel::CanvasPanel;
use super::paint::faded;
use crate::domain::canvas::{BoardRect, CanvasSpec};
use crate::theme::ThemeTokens;
use crate::ui::components::{Activate, DevId, KeyboardStop};
use crate::ui::dev_ids;
use gpui_kit::*;
use rust_i18n::t;

/// Pixels of the minimap per board unit, and the bounds it shows.
fn minimap_scale(all: &BoardRect, (w, h): (f32, f32)) -> f32 {
    (w / all.w.max(1) as f32).min(h / all.h.max(1) as f32)
}

fn paint_minimap(spec: &CanvasSpec, shown: BoardRect, theme: &ThemeTokens, bounds: Bounds<Pixels>, window: &mut Window) {
    let Some(all) = spec.bounds().map(|b| b.union(&shown)) else { return };
    let scale = minimap_scale(&all, (bounds.size.width.as_f32(), bounds.size.height.as_f32()));
    let place = |rect: &BoardRect| {
        let x = bounds.origin.x.as_f32() + (rect.x - all.x) as f32 * scale;
        let y = bounds.origin.y.as_f32() + (rect.y - all.y) as f32 * scale;
        Bounds::new(point(px(x), px(y)), size(px(rect.w as f32 * scale), px(rect.h as f32 * scale)))
    };
    for group in &spec.groups {
        window.paint_quad(fill(place(&group.rect), faded(theme.border, theme.canvas_group_fill_opacity)));
    }
    for item in &spec.items {
        window.paint_quad(fill(place(&item.rect()), theme.text_muted));
    }
    window.paint_quad(fill(place(&shown), faded(theme.accent_brand, theme.canvas_group_fill_opacity)).border_widths(theme.border_width_hairline).border_color(theme.accent_brand));
}

impl CanvasPanel {
    /// Moves the view so the board point under a minimap click is in the middle.
    fn jump_from_minimap(&mut self, event: &MouseDownEvent, cx: &mut Context<Self>) {
        let (Some(frame), Some(spec)) = (self.frame(), self.spec()) else { return };
        let shown = visible(self.view, &frame);
        let Some(all) = spec.bounds().map(|b| b.union(&shown)) else { return };
        let (w, h) = (self.theme.canvas_minimap_width.as_f32(), self.theme.canvas_minimap_height.as_f32());
        let scale = minimap_scale(&all, (w, h));
        let origin = (frame.x + frame.width - w - self.theme.spacing_md.as_f32(), frame.y + frame.height - h - self.theme.spacing_md.as_f32());
        let at = ((event.position.x.as_f32() - origin.0) / scale + all.x as f32, (event.position.y.as_f32() - origin.1) / scale + all.y as f32);
        self.view = centred_on(self.view, at);
        cx.notify();
    }

    /// The minimap, at the board's bottom right.
    pub(super) fn render_minimap(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let (frame, spec) = (self.frame()?, self.spec()?.clone());
        if !self.aids.minimap || spec.items.is_empty() {
            return None;
        }
        let (theme, shown) = (self.theme.clone(), visible(self.view, &frame));
        let paint_theme = theme.clone();
        let surface = canvas(|_, _, _| {}, move |bounds, (), window, _| paint_minimap(&spec, shown, &paint_theme, bounds, window)).size_full();
        let map = div()
            .dev_id(dev_ids::CANVAS_MINIMAP)
            .absolute()
            .bottom(theme.spacing_md)
            .right(theme.spacing_md)
            .w(theme.canvas_minimap_width)
            .h(theme.canvas_minimap_height)
            .rounded(theme.radius_md)
            .overflow_hidden()
            .bg(theme.bg_card)
            .border(theme.border_width_hairline)
            .border_color(theme.border)
            .cursor_pointer()
            .on_mouse_down(MouseButton::Left, cx.listener(|this, event: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                this.jump_from_minimap(event, cx);
            }))
            .child(surface);
        Some(map.into_any_element())
    }

    /// The outline of groups, at the board's top left.
    pub(super) fn render_outline(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let spec = self.spec()?;
        if !self.aids.outline {
            return None;
        }
        let theme = &self.theme;
        let panel = cx.entity().downgrade();
        let rows = spec.groups.iter().map(|group| {
            let (rect, depth) = (group.rect, spec.group_depth(group.id));
            let count = spec.posts_in(&rect).len();
            let indent = theme.outline_indent * depth as f32;
            div().dev_id(dev_ids::item(dev_ids::CANVAS_OUTLINE, &group.id.to_string())).pl(indent).py(theme.spacing_2xs).flex().gap(theme.inline_gap).cursor_pointer().rounded(theme.radius_sm).hover(|d| d.bg(theme.bg_app))
                .child(div().flex_1().min_w_0().truncate().text_size(theme.font_size_sm).text_color(theme.text_primary).child(group.label.clone()))
                .child(div().text_size(theme.font_size_xs).text_color(theme.text_muted).child(count.to_string()))
                .pressable(theme, group.label.clone(), zoom_to(panel.clone(), rect))
        });
        let rows: Vec<_> = rows.collect();
        let empty = rows.is_empty().then(|| div().text_size(theme.font_size_sm).text_color(theme.text_muted).child(t!("canvas.outline.empty").to_string()));
        let title = div().text_size(theme.font_size_xs).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_muted).child(t!("canvas.outline.title").to_string());
        let panel = div().absolute().top(theme.spacing_md).left(theme.spacing_md).w(theme.canvas_outline_width).p(theme.spacing_sm).flex().flex_col().gap(theme.spacing_xs).rounded(theme.radius_md).bg(theme.bg_card).border(theme.border_width_hairline).border_color(theme.border).shadow_md()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(title).children(rows).children(empty);
        Some(panel.into_any_element())
    }
}

/// Zooming `panel` to `rect`, as a keyboard-or-click activation.
fn zoom_to(panel: WeakEntity<CanvasPanel>, rect: BoardRect) -> Activate {
    std::rc::Rc::new(move |_, cx| {
        let _ = panel.update(cx, |this, cx| this.zoom_to(Some(rect), cx));
    })
}
