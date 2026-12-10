//! The bench entity: the open graph, its last run, the camera, the selection and the gesture
//! in progress. Every change re-runs the graph (cached nodes come back at once) and asks the
//! shell to save it.

use super::AlchemyEvent;
pub use super::kinds::{Choices, Gesture, RunState};
use crate::domain::alchemy::{AlchemySpec, Evaluation, Evaluator, NodeId};
use crate::domain::PostId;
use crate::state::AlchemyLibrary;
use crate::theme::ThemeTokens;
use crate::ui::features::mind_graph::viewport::{Frame, Viewport};
use crate::ui::menus::OpenMenu;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::*;
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

/// The node editor.
pub struct AlchemyPanel {
    pub(super) graph: Option<PostId>,
    pub(super) title: String,
    pub(super) spec: AlchemySpec,
    pub(super) evaluator: Evaluator,
    pub(super) evaluation: Evaluation,
    pub(super) library: Rc<AlchemyLibrary>,
    pub(super) choices: Choices,
    pub(super) theme: ThemeTokens,
    pub(super) view: Viewport,
    pub(super) frame: Rc<Cell<Option<Frame>>>,
    pub(super) selected: BTreeSet<NodeId>,
    pub(super) gesture: Option<Gesture>,
    /// The last pointer position over the canvas (window pixels).
    pub(super) pointer: (f32, f32),
    /// The open menu (Add or a node's), and where it opened (window pixels).
    pub(super) menu: OpenMenu,
    pub(super) menu_at: Option<(f32, f32)>,
    /// The Add menu's search field, and the bench point new nodes land on.
    pub(super) search: Entity<InputState>,
    pub(super) adding: Option<(f32, f32)>,
    /// A refused link's reason or a short status line.
    pub(super) notice: Option<String>,
    pub(super) run: RunState,
    /// Why the call for a request failed, by its key: shown on its node with Retry, never cached.
    pub(super) failed: BTreeMap<String, String>,
    pub(super) focus: FocusHandle,
    /// The sidebar's text field for the selected node's text setting.
    pub(super) field: Entity<InputState>,
    pub(super) field_for: Option<(NodeId, &'static str)>,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<AlchemyEvent> for AlchemyPanel {}

impl AlchemyPanel {
    pub fn new(theme: ThemeTokens, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(super::labels::tr("alchemy.add.search")));
        let field = cx.new(|cx| InputState::new(window, cx));
        let on_search = cx.subscribe(&search, |_, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        });
        let on_field = cx.subscribe(&field, |this: &mut Self, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                this.field_changed(cx);
            }
        });
        Self {
            graph: None, title: String::new(), spec: AlchemySpec::default(), evaluator: Evaluator::default(), evaluation: Evaluation::default(),
            library: Rc::new(AlchemyLibrary::default()), choices: Choices::default(), theme, view: Viewport::default(), frame: Rc::new(Cell::new(None)),
            selected: BTreeSet::new(), gesture: None, pointer: (0.0, 0.0), menu: OpenMenu::default(), menu_at: None, search, adding: None,
            notice: None, run: RunState::Idle, failed: BTreeMap::new(), focus: cx.focus_handle(), field, field_for: None, _subscriptions: vec![on_search, on_field],
        }
    }

    /// Opens graph `graph` titled `title` holding `spec`, read over `library`.
    pub fn load(&mut self, graph: PostId, title: String, spec: AlchemySpec, library: AlchemyLibrary, cx: &mut Context<Self>) {
        (self.graph, self.title, self.spec) = (Some(graph), title, spec);
        (self.library, self.evaluator, self.view) = (Rc::new(library), Evaluator::default(), Viewport::default());
        (self.selected, self.gesture, self.notice, self.run, self.field_for) = (BTreeSet::new(), None, None, RunState::Idle, None);
        self.failed.clear();
        self.refresh(cx);
    }

    /// Back to the recipes and saved graphs.
    pub fn close(&mut self, cx: &mut Context<Self>) {
        self.graph = None;
        self.menu.close();
        cx.notify();
    }

    /// The open graph, if any.
    pub fn graph(&self) -> Option<&PostId> {
        self.graph.as_ref()
    }

    pub fn set_library(&mut self, library: AlchemyLibrary, cx: &mut Context<Self>) {
        self.library = Rc::new(library);
        self.refresh(cx);
    }

    pub fn set_choices(&mut self, choices: Choices, cx: &mut Context<Self>) {
        self.choices = choices;
        cx.notify();
    }

    pub fn set_theme(&mut self, theme: &ThemeTokens, cx: &mut Context<Self>) {
        if &self.theme != theme {
            self.theme = theme.clone();
            cx.notify();
        }
    }

    /// An agent answered the request cached under `key` of `graph`.
    pub fn answered(&mut self, graph: &PostId, key: String, answer: String, cx: &mut Context<Self>) {
        if self.graph.as_ref() != Some(graph) {
            return;
        }
        self.failed.remove(&key);
        self.spec.answers.insert(key, answer);
        self.returned();
        self.refresh(cx);
    }

    /// Re-runs the graph and repaints.
    pub(super) fn refresh(&mut self, cx: &mut Context<Self>) {
        self.evaluation = self.evaluator.evaluate(&self.spec, self.library.as_ref());
        cx.notify();
    }

    /// Re-runs the graph and asks the shell to save it.
    pub(super) fn changed(&mut self, cx: &mut Context<Self>) {
        self.refresh(cx);
        if let Some(graph) = self.graph.clone() {
            cx.emit(AlchemyEvent::Save(graph, self.spec.clone()));
        }
    }

    pub(super) fn frame(&self) -> Option<Frame> {
        self.frame.get()
    }
}
