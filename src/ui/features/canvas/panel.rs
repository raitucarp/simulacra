//! The canvas view entity: the board on screen (pan and zoom through the Mind Graph's
//! viewport), the selection, the gesture under way and the panels shown beside the board.

use super::events::{CanvasData, CanvasEvent, OpenCanvas};
use crate::domain::canvas::layout::Guides;
use crate::domain::canvas::CanvasSpec;
use crate::domain::PostId;
use crate::theme::ThemeTokens;
use crate::ui::features::mind_graph::viewport::{Frame, Viewport};
use gpui_kit::component::input::InputState;
use gpui_kit::*;
use std::cell::Cell;
use std::rc::Rc;

/// What a press started.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Gesture {
    /// Dragging the board: pointer and pan at the press.
    Pan { origin: (f32, f32), pan: (f32, f32) },
    /// Dragging cards: the board point pressed and where each card started.
    Move { origin: (f32, f32), start: Vec<(PostId, (i32, i32))>, moved: bool },
    /// A selection box from `origin` to `to` (window pixels).
    Lasso { origin: (f32, f32), to: (f32, f32) },
    /// A connection being drawn from a card's handle to the pointer.
    Connect { from: PostId, to: (f32, f32) },
}

/// A connection waiting for its type: its ends and where the picker opens.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Pending {
    pub from: PostId,
    pub to: PostId,
    pub at: (f32, f32),
}

/// The shelf's tabs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum ShelfTab {
    #[default]
    Recent,
    Search,
    Collections,
    Thread,
}

/// Which side panels and aids are on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Aids {
    pub shelf: bool,
    pub minimap: bool,
    pub outline: bool,
    pub snap: bool,
}

/// The research canvas screen.
pub struct CanvasPanel {
    pub(super) data: CanvasData,
    pub(super) theme: ThemeTokens,
    pub(super) view: Viewport,
    /// Board bounds of the last paint, for hit testing.
    pub(super) frame: Rc<Cell<Option<Frame>>>,
    pub(super) selection: Vec<PostId>,
    pub(super) link: Option<u32>,
    pub(super) hovered: Option<PostId>,
    pub(super) gesture: Option<Gesture>,
    pub(super) guides: Guides,
    pub(super) pending: Option<Pending>,
    /// The board point of the last right press (where "Add sticky here" writes).
    pub(super) context_at: (i32, i32),
    pub(super) aids: Aids,
    pub(super) shelf_tab: ShelfTab,
    pub(super) collection: usize,
    pub(super) search: Entity<InputState>,
    pub(super) label: Entity<InputState>,
    pub(super) focus: FocusHandle,
    /// The canvas the view was last fitted to.
    pub(super) fitted: Option<PostId>,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<CanvasEvent> for CanvasPanel {}

impl CanvasPanel {
    pub fn new(theme: ThemeTokens, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(rust_i18n::t!("canvas.shelf.search").to_string()));
        let label = cx.new(|cx| InputState::new(window, cx).placeholder(rust_i18n::t!("canvas.link.label_hint").to_string()));
        let subscriptions = vec![cx.observe(&search, |_, _, cx| cx.notify()), super::link_inspector::watch_label(&label, window, cx)];
        let aids = Aids { shelf: true, minimap: true, outline: false, snap: true };
        Self {
            data: CanvasData::default(), theme, view: Viewport::default(), frame: Rc::new(Cell::new(None)), selection: Vec::new(), link: None, hovered: None,
            gesture: None, guides: Guides::default(), pending: None, context_at: (0, 0), aids, shelf_tab: ShelfTab::default(), collection: 0,
            search, label, focus: cx.focus_handle(), fitted: None, _subscriptions: subscriptions,
        }
    }

    /// Shows `data`; a newly opened canvas starts fitted, a changed one keeps the view.
    pub fn set_data(&mut self, data: CanvasData, cx: &mut Context<Self>) {
        if self.data != data {
            let switched = self.canvas_id() != data.canvas.as_ref().map(|c| &c.id);
            self.data = data;
            if switched {
                (self.selection, self.link, self.pending, self.fitted) = (Vec::new(), None, None, None);
            }
            self.selection.retain(|post| self.data.canvas.as_ref().is_some_and(|c| c.spec.holds(post)));
            cx.notify();
        }
    }

    pub fn set_theme(&mut self, theme: &ThemeTokens, cx: &mut Context<Self>) {
        if &self.theme != theme {
            self.theme = theme.clone();
            cx.notify();
        }
    }

    pub fn focus_handle(&self) -> FocusHandle {
        self.focus.clone()
    }

    pub(super) fn canvas_id(&self) -> Option<&PostId> {
        self.data.canvas.as_ref().map(|canvas| &canvas.id)
    }

    pub(super) fn open(&self) -> Option<&OpenCanvas> {
        self.data.canvas.as_ref()
    }

    pub(super) fn spec(&self) -> Option<&CanvasSpec> {
        self.data.canvas.as_ref().map(|canvas| &canvas.spec)
    }

    /// Changes the board and asks the shell to keep it.
    pub(super) fn edit(&mut self, cx: &mut Context<Self>, change: impl FnOnce(&mut CanvasSpec)) {
        let Some(canvas) = self.data.canvas.as_mut() else { return };
        change(&mut canvas.spec);
        cx.emit(CanvasEvent::Save(canvas.id.clone(), canvas.spec.clone()));
        cx.notify();
    }

    /// Asks the shell for something about the open canvas.
    pub(super) fn ask(&self, cx: &mut Context<Self>, event: impl FnOnce(PostId) -> CanvasEvent) {
        if let Some(id) = self.canvas_id().cloned() {
            cx.emit(event(id));
        }
    }
}
