//! [`StudioHost`]: what the shell keeps of the Text studio: the post it is open on, its tab and
//! lenses, the stack being edited (saved with the post on every change), the World tab's field,
//! and the agent runs in flight.

use crate::domain::text_ops::lens::lighting::Lighting;
use crate::domain::text_ops::lens::overlays::Overlay;
use crate::domain::text_ops::lens::world::WorldKind;
use crate::domain::text_ops::TextStudio;
use crate::domain::{PostId, ProfileId};
use crate::ui::features::text_studio::StudioTab;
use gpui_kit::component::input::InputState;
use gpui_kit::Entity;

/// An agent run of one modifier: the input hash its answer is kept under.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StudioRun {
    pub modifier: u32,
    pub hash: String,
    pub agent: ProfileId,
}

/// The studio, open on one post.
pub struct StudioSession {
    pub post: PostId,
    pub tab: StudioTab,
    pub studio: TextStudio,
    pub lighting: Lighting,
    pub overlay: Overlay,
    pub world_kind: WorldKind,
    pub world_input: Entity<InputState>,
    pub running: Vec<StudioRun>,
    pub problem: Option<String>,
    /// Open beside the post editor: the text is the editor's, "Apply" writes into it.
    pub from_editor: bool,
}

/// The studio of one window.
#[derive(Default)]
pub struct StudioHost {
    pub open: Option<StudioSession>,
}

impl StudioHost {
    /// The session, when open on `post`.
    pub fn on(&mut self, post: &PostId) -> Option<&mut StudioSession> {
        self.open.as_mut().filter(|session| &session.post == post)
    }
}

/// Posts the Text studio place lists.
const PLACE_ROWS: usize = 40;

impl super::view::AppView {
    /// The Text studio place (the Shape workspace).
    pub(super) fn studio_page(&self, bind: &super::binder::Binder) -> gpui_kit::AnyElement {
        let rows = self.state.studio_rows(PLACE_ROWS);
        let view = crate::ui::features::text_studio::PlaceView { rows: &rows, on_event: self.data_action(bind) };
        crate::ui::features::text_studio::render_studio_place(&view, &self.theme)
    }
}
