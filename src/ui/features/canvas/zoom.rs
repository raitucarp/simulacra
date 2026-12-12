//! P15 (U-26): zoom without a wheel. Ctrl+= and Ctrl+- zoom in and out around the middle of
//! the board, Ctrl+0 goes back to 100%, and the pill at the board's bottom left shows the
//! level between − and + buttons (a click on the level is Ctrl+0). Zooming moves the view,
//! not the cards, so it is never a step for Undo.

use super::board::fit;
use super::panel::CanvasPanel;
use crate::ui::components::{icon_button, DevId};
use crate::ui::dev_ids;
use crate::ui::features::mind_graph::viewport::KEY_ZOOM_STEP;
use crate::ui::icons::LucideIcon;
use crate::ui::keymap::{chord_for, chord_text, reach_label_key, Reach, ReachKey, ShortcutTarget};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::Sizable;
use gpui_kit::*;
use rust_i18n::t;

/// Percent of zoom 1 (one board unit per pixel).
const PERCENT: f32 = 100.0;

/// The level of `zoom` as the pill writes it (`125%`).
pub(super) fn zoom_label(zoom: f32) -> String {
    t!("canvas.zoom.level", percent = (zoom * PERCENT).round() as i32).to_string()
}

/// What a zoom key does, with its key: "Zoom in (Ctrl+=)".
fn tip(key: ReachKey) -> String {
    let what = t!(reach_label_key(key)).to_string();
    chord_for(ShortcutTarget::Reach(key)).map_or_else(|| what.clone(), |chord| format!("{what} ({})", chord_text(chord)))
}

impl CanvasPanel {
    /// The board's zoom keys; any other key goes on to the shell.
    pub(super) fn on_canvas_key(&mut self, action: &Reach, _: &mut Window, cx: &mut Context<Self>) {
        match action.0 {
            ReachKey::ZoomIn => self.zoom_by(KEY_ZOOM_STEP),
            ReachKey::ZoomOut => self.zoom_by(KEY_ZOOM_STEP.recip()),
            ReachKey::ZoomReset => self.zoom_by(self.view.zoom.recip()),
            _ => return cx.propagate(),
        }
        cx.notify();
    }

    /// Zooms by `factor` (within the limits) around the middle of the board.
    pub(super) fn zoom_by(&mut self, factor: f32) {
        let Some(frame) = self.frame() else { return };
        let centre = (frame.x + frame.width / 2.0, frame.y + frame.height / 2.0);
        self.view.zoom_at(&frame, fit(&frame), centre, factor);
    }

    fn zoom_button(&self, id: &'static str, icon: LucideIcon, key: ReachKey, cx: &mut Context<Self>) -> Button {
        icon_button(id, icon, tip(key)).on_click(cx.listener(move |this, _, window, cx| this.on_canvas_key(&Reach(key), window, cx)))
    }

    /// The pill: −, the level (a click resets it) and +.
    pub(super) fn render_zoom_pill(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = &self.theme;
        let level = Button::new(dev_ids::CANVAS_ZOOM_RESET).ghost().small().label(zoom_label(self.view.zoom)).tooltip(tip(ReachKey::ZoomReset)).on_click(cx.listener(|this, _, window, cx| this.on_canvas_key(&Reach(ReachKey::ZoomReset), window, cx)));
        div()
            .dev_id(dev_ids::CANVAS_ZOOM)
            .absolute()
            .bottom(theme.spacing_md)
            .left(theme.spacing_md)
            .flex()
            .items_center()
            .gap(theme.spacing_3xs)
            .p(theme.spacing_3xs)
            .rounded(theme.radius_full)
            .bg(theme.bg_card)
            .border(theme.border_width_hairline)
            .border_color(theme.border)
            .shadow_md()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(self.zoom_button(dev_ids::CANVAS_ZOOM_OUT, LucideIcon::Minus, ReachKey::ZoomOut, cx))
            .child(level)
            .child(self.zoom_button(dev_ids::CANVAS_ZOOM_IN, LucideIcon::Plus, ReachKey::ZoomIn, cx))
    }
}
