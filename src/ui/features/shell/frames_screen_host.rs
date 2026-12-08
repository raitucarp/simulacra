//! The Frames screen in the shell: the network's frames as the screen lists them. A board
//! opened from it shows in its place (with the inspector beside it) until Back.

use super::binder::Binder;
use super::view::AppView;
use crate::ui::features::frames::{render_frames_screen, FrameRow, FramesScreenView};
use gpui_kit::*;

impl AppView {
    /// The Frames screen as it stands.
    pub(super) fn frames_page(&self, bind: &Binder) -> AnyElement {
        let rows = self.state.frame_listings().into_iter().filter_map(|listing| self.state.get_post(&listing.id).map(|post| FrameRow { listing, post })).collect();
        render_frames_screen(FramesScreenView { rows, on_event: self.data_action(bind) }, &self.theme)
    }
}
