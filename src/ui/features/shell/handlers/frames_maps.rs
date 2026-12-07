//! Map-shaped boards in the shell: drawing a link from one piece to the next, flipping its
//! sign, naming its relation (or writing its own words), taking it away, keeping or dropping
//! an agent's suggested link, and dragging a concept-map piece to a new spot.

use super::super::frames_map_host::Drag;
use super::super::view::AppView;
use crate::domain::canvas::LinkKind;
use crate::domain::frames::{clamp_spot, grid_spot};
use crate::domain::PostId;
use crate::ui::features::composer::publish_error_message;
use crate::ui::features::data::tr;
use crate::ui::features::frames::{FrameEvent, MapEvent};
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::*;

impl AppView {
    /// Routes one map event of the open board.
    pub(in crate::ui::features::shell) fn on_map_event(&mut self, event: MapEvent, window: &mut Window, cx: &mut Context<Self>) {
        let Some(frame) = self.frames.board.clone() else { return };
        use MapEvent as M;
        let result = match event {
            M::StartLink(piece) => {
                self.frames.map.linking = Some(piece);
                Ok(())
            }
            M::CancelLink | M::CancelName => {
                (self.frames.map.linking, self.frames.map.naming) = (None, None);
                Ok(())
            }
            M::FinishLink(to) => return self.finish_link(&frame, to, window, cx),
            M::Flip(id) => self.state.flip_link(&frame, id),
            M::Relation(id, kind) => self.state.relabel_link(&frame, id, kind, ""),
            M::Name(id) => {
                self.name_link(&frame, id, window, cx);
                Ok(())
            }
            M::SaveName => self.save_link_name(&frame, cx),
            M::Remove(id) => self.state.unlink_pieces(&frame, id),
            M::Keep(piece) => self.state.keep_suggestion(&frame, &piece).map(drop),
            M::Drop(piece) => self.state.drop_suggestion(&piece),
            M::Grab(piece, at) => {
                self.grab_piece(&frame, piece, at);
                Ok(())
            }
            M::Drag(at) => {
                self.drag_piece(at);
                Ok(())
            }
            M::Release => self.release_piece(&frame),
        };
        if let Err(err) = result {
            self.notify_data(publish_error_message(&err), window, cx);
        }
    }

    /// Ends the link being drawn at `to`.
    fn finish_link(&mut self, frame: &PostId, to: PostId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(from) = self.frames.map.linking.take() else { return };
        match self.state.connect_pieces(frame, &from, &to) {
            Ok(Some(_)) => {}
            Ok(None) => self.notify_data(tr("frames.map.already"), window, cx),
            Err(err) => self.notify_data(publish_error_message(&err), window, cx),
        }
    }

    /// Opens the field for the own words of link `id`, holding its words so far.
    fn name_link(&mut self, frame: &PostId, id: u32, window: &mut Window, cx: &mut Context<Self>) {
        let words = self.state.frame(frame).and_then(|(_, spec)| spec.edge(id)).filter(|edge| edge.kind == Some(LinkKind::Custom)).map(|edge| edge.label.clone()).unwrap_or_default();
        let hint = tr("frames.map.own_words_hint");
        let input = cx.new(|cx| InputState::new(window, cx).placeholder(hint).default_value(words));
        let enter = cx.subscribe_in(&input, window, |this: &mut AppView, _, event: &InputEvent, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                this.on_frame_event(FrameEvent::Map(MapEvent::SaveName), window, cx);
            }
        });
        input.update(cx, |field, cx| field.focus(window, cx));
        self.frames.map.subscriptions = vec![enter];
        self.frames.map.naming = Some((id, input));
    }

    /// Saves the words written for the link being named (empty words change nothing).
    fn save_link_name(&mut self, frame: &PostId, cx: &mut Context<Self>) -> crate::error::Result<()> {
        let Some((id, input)) = self.frames.map.naming.take() else { return Ok(()) };
        let words = input.read(cx).value().trim().to_string();
        if words.is_empty() {
            return Ok(());
        }
        self.state.relabel_link(frame, id, LinkKind::Custom, &words)
    }

    /// Grabs `piece` of `frame` at window point `at`, from where it shows now.
    fn grab_piece(&mut self, frame: &PostId, piece: PostId, at: (i32, i32)) {
        let pieces = self.state.frame_pieces(frame);
        let Some(index) = pieces.iter().position(|found| found.id == piece) else { return };
        let start = self.state.frame(frame).and_then(|(_, spec)| spec.spot(&piece)).unwrap_or_else(|| grid_spot(index, pieces.len()));
        self.frames.map.drag = Some(Drag { piece, from: at, start, now: start });
    }

    /// Moves the grabbed piece with the pointer, now at window point `at`.
    fn drag_piece(&mut self, at: (i32, i32)) {
        let side = self.theme.frame_map_size.as_f32();
        if let Some(drag) = self.frames.map.drag.as_mut() {
            let (dx, dy) = ((at.0 - drag.from.0) as f32 / side, (at.1 - drag.from.1) as f32 / side);
            drag.now = clamp_spot((drag.start.0 + dx, drag.start.1 + dy));
        }
    }

    /// Lets the grabbed piece go, saving its spot if it moved.
    fn release_piece(&mut self, frame: &PostId) -> crate::error::Result<()> {
        match self.frames.map.drag.take() {
            Some(drag) if drag.now != drag.start => self.state.place_on_map(frame, &drag.piece, drag.now),
            _ => Ok(()),
        }
    }
}
