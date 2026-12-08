//! Frames in the shell: the board open on the timeline, the frame opened last (for "Add to
//! …"), the slot being written in, the gallery, and the views they render.

use super::binder::Binder;
use super::view::AppView;
use crate::domain::frames::{mode_of, output_of, Family, ToolKey};
use crate::domain::rules::title_of;
use crate::domain::PostId;
use crate::state::NavigationTab;
use crate::ui::features::data::{DataAction, DataEvent};
use crate::ui::features::frames::{render_board, render_gallery, BoardView, FrameEvent, GalleryView, PieceView, Writing};
use gpui_kit::component::input::InputState;
use gpui_kit::*;

/// The open "Think it through…" gallery.
pub struct Gallery {
    pub tab: Family,
    /// The tool picked (the question step shows).
    pub picked: Option<ToolKey>,
    /// The post the frame will be about.
    pub about: Option<PostId>,
    pub question: Entity<InputState>,
    pub problem: Option<String>,
    /// Enter in the question starts the frame.
    pub(super) _enter: Subscription,
}

/// What Frames keeps for the session.
#[derive(Default)]
pub struct FramesHost {
    /// The frame whose board is open.
    pub board: Option<PostId>,
    /// The frame opened last ("Add to …" in other posts' menus).
    pub last: Option<PostId>,
    pub writing: Option<Writing>,
    pub gallery: Option<Gallery>,
    /// Tree pieces whose branches are folded on the board.
    pub collapsed: std::collections::HashSet<PostId>,
    /// A map-shaped board: the link being drawn or named, the piece being dragged.
    pub map: super::frames_map_host::MapHost,
    pub(super) subscriptions: Vec<Subscription>,
}

impl AppView {
    /// The pieces of `frame` as the board shows them.
    fn piece_views(&self, frame: &PostId, tool: ToolKey) -> Vec<PieceView> {
        self.state.frame_pieces(frame).into_iter().filter_map(|piece| {
            let post = self.state.get_post(&piece.id)?;
            let author = self.state.author_of(post).name.clone();
            Some(PieceView { output: output_of(tool, &piece.place), text: title_of(&post.content), author, linked: piece.linked, id: piece.id, place: piece.place })
        }).collect()
    }

    /// Whether some agent could be asked now: one has a working engine and it is not quiet.
    pub(super) fn frame_agents_ready(&self, frame: &PostId) -> bool {
        let Some(post) = self.state.get_post(frame) else { return false };
        let quiet = self.state.preferences().agents.is_quiet_at(crate::time::local_now().hour() as u32);
        !quiet && self.state.room_for(post).into_iter().any(|agent| self.frame_engine_allowed(agent))
    }

    /// The open board, while the timeline or the Frames screen shows.
    pub(super) fn frame_board(&self, bind: &Binder) -> Option<AnyElement> {
        if !matches!(self.state.active_tab, NavigationTab::Timeline | NavigationTab::Frames) {
            return None;
        }
        let id = self.frames.board.as_ref()?;
        let (post, spec) = self.state.frame(id)?;
        let pieces = self.piece_views(id, spec.tool);
        let view = BoardView {
            frame: id.clone(),
            tool: spec.tool,
            question: title_of(&post.content),
            spec,
            map: self.map_view(spec, &pieces),
            pieces,
            selected: self.feed.selected_thread_post_id.clone(),
            writing: self.frames.writing.as_ref(),
            mode: mode_of(spec),
            collapsed: &self.frames.collapsed,
            can_ask: self.frame_agents_ready(id),
            on_event: self.data_action(bind),
        };
        Some(render_board(view, &self.theme))
    }

    /// The open gallery and the event closing it.
    pub(super) fn frame_gallery_overlay(&self, on_event: DataAction) -> Option<(Stateful<Div>, DataEvent)> {
        let gallery = self.frames.gallery.as_ref()?;
        let about = gallery.about.as_ref().and_then(|id| self.state.get_post(id)).map(|post| title_of(&post.content));
        let view = GalleryView { tab: gallery.tab, picked: gallery.picked, question: &gallery.question, about, problem: gallery.problem.clone(), on_event };
        Some((render_gallery(view, &self.theme), DataEvent::Frame(FrameEvent::CloseGallery)))
    }

    /// The frame opened last, for other posts' "Add to …".
    pub(super) fn last_frame(&self) -> Option<(PostId, ToolKey, String)> {
        let id = self.frames.last.as_ref()?;
        let (post, spec) = self.state.frame(id)?;
        Some((id.clone(), spec.tool, title_of(&post.content)))
    }
}
