//! Dragging a concept-map piece: pressing its card grabs it at that window point; while one is
//! grabbed the square reports every move and the release (also outside it), and the shell
//! moves the piece by how far the pointer went.

use super::board::BoardView;
use super::map::{MapEvent, Placed};
use super::FrameEvent;
use crate::domain::frames::Shape;
use crate::ui::features::data::{DataAction, DataEvent};
use gpui_kit::*;

/// A window point in whole pixels.
pub fn point_of(position: Point<Pixels>) -> (i32, i32) {
    (position.x.as_f32().round() as i32, position.y.as_f32().round() as i32)
}

fn emit(on_event: &DataAction, event: MapEvent, window: &mut Window, cx: &mut App) {
    on_event(DataEvent::Frame(FrameEvent::Map(event)), window, cx);
}

/// `card` that can be grabbed, on a board whose pieces may be moved (concept maps).
pub fn grab<E: InteractiveElement>(card: E, placed: &Placed<'_>, board: &BoardView<'_>) -> E {
    if board.tool.shape() != Shape::Map || board.map.linking.is_some() {
        return card;
    }
    let (on_event, id) = (board.on_event.clone(), placed.piece.id.clone());
    card.on_mouse_down(MouseButton::Left, move |event: &MouseDownEvent, window: &mut Window, cx: &mut App| emit(&on_event, MapEvent::Grab(id.clone(), point_of(event.position)), window, cx))
}

/// `square`, reporting moves and the release while a piece is grabbed.
pub fn draggable<E: InteractiveElement>(square: E, board: &BoardView<'_>) -> E {
    if board.map.dragging.is_none() {
        return square;
    }
    let (moving, up, out) = (board.on_event.clone(), board.on_event.clone(), board.on_event.clone());
    square
        .on_mouse_move(move |event: &MouseMoveEvent, window: &mut Window, cx: &mut App| {
            let event = if event.pressed_button == Some(MouseButton::Left) { MapEvent::Drag(point_of(event.position)) } else { MapEvent::Release };
            emit(&moving, event, window, cx);
        })
        .on_mouse_up(MouseButton::Left, move |_: &MouseUpEvent, window: &mut Window, cx: &mut App| emit(&up, MapEvent::Release, window, cx))
        .on_mouse_up_out(MouseButton::Left, move |_: &MouseUpEvent, window: &mut Window, cx: &mut App| emit(&out, MapEvent::Release, window, cx))
}
