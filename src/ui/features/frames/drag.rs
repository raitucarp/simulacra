//! Dragging a piece from one place of a board to another: the piece card is the handle (it
//! carries a [`DraggedPiece`], drawn as a chip of its first line under the pointer) and every
//! slot takes the drop, tinting while a piece hovers it. A drop sends the same
//! [`FrameEvent::Move`] as the piece's Move to ▸ menu.

use super::FrameEvent;
use crate::domain::frames::Place;
use crate::domain::PostId;
use crate::theme::ThemeTokens;
use crate::ui::features::data::{DataAction, DataEvent};
use gpui_kit::*;

/// A piece being dragged.
#[derive(Clone)]
pub struct DraggedPiece {
    pub frame: PostId,
    pub piece: PostId,
    /// Where it sits now.
    pub from: Place,
    pub text: String,
    pub theme: ThemeTokens,
}

impl Render for DraggedPiece {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let theme = &self.theme;
        div()
            .max_w(theme.frame_gallery_card_width)
            .px(theme.spacing_sm)
            .py(theme.spacing_xs)
            .rounded(theme.radius_sm)
            .bg(theme.bg_elevated)
            .border(theme.border_width_hairline)
            .border_color(theme.accent_brand)
            .text_size(theme.font_size_2xs)
            .text_color(theme.text_primary)
            .truncate()
            .child(self.text.clone())
    }
}

/// The move dropping `dragged` on `place` of the board of `frame` makes, if any (a piece of
/// another board, or dropped where it already sits, makes none).
pub fn drop_move(dragged: &DraggedPiece, frame: &PostId, place: &Place) -> Option<FrameEvent> {
    (&dragged.frame == frame && &dragged.from != place).then(|| FrameEvent::Move { frame: frame.clone(), piece: dragged.piece.clone(), place: place.clone() })
}

/// `element` taking pieces dropped on `place` of the board of `frame`.
pub fn drop_target(element: Stateful<Div>, frame: &PostId, place: &Place, on_event: &DataAction, theme: &ThemeTokens) -> Stateful<Div> {
    let (frame, place, on_event, tint) = (frame.clone(), place.clone(), on_event.clone(), theme.accent_brand_subtle);
    element.drag_over::<DraggedPiece>(move |slot, _, _, _| slot.bg(tint)).on_drop(move |dragged: &DraggedPiece, window, cx| {
        if let Some(event) = drop_move(dragged, &frame, &place) {
            on_event(DataEvent::Frame(event), window, cx);
        }
    })
}
