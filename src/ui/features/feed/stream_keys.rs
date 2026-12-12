//! P14 (U-23): the stream's keyboard. The stream is one stop in the Tab order: the post it has
//! open (its cursor) holds the focus, j / k or the arrows move it, Enter opens the thread, r
//! replies, l likes and "." opens the post's menu. Tab and Shift+Tab leave the stream instead
//! of walking through every button of every card. The bindings are rows of the central keymap
//! (`crate::ui::keymap`), live only while no text field inside the stream has the keyboard.

use gpui_kit::component::menu::ShowContextMenu;
use gpui_kit::{actions, Action, App, FocusHandle, InteractiveElement, Window};
use std::rc::Rc;

actions!(stream, [NextPost, PreviousPost, OpenPost, ReplyToPost, LikePost, LeaveStream, LeaveStreamBack]);

/// Key context of the stream column.
pub const STREAM_KEY_CONTEXT: &str = "PostStream";
/// Where the stream keys are bound: in the stream, never while a text field in it is focused.
pub const STREAM_KEY_PREDICATE: &str = "PostStream && !Input";
/// How many tab stops leaving the stream may pass (the controls of the cards on screen).
const LEAVE_LIMIT: usize = 512;

/// A key of the stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamKey {
    Next,
    Previous,
    Open,
    Reply,
    Like,
    /// The post's "…" menu, as a right click on the card would open it.
    Menu,
    /// Tab: on to whatever follows the stream.
    Leave,
    /// Shift+Tab: back to whatever comes before it.
    LeaveBack,
}

/// What the shell does on a stream key (leaving and the menu are handled here).
pub type StreamKeyCallback = Rc<dyn Fn(StreamKey, &mut Window, &mut App)>;

/// The stream's focus: the column (home of the keys, and where focus falls back to when the
/// open post scrolls out of the list) and the card of the open post (the roving stop).
#[derive(Clone)]
pub struct StreamFocus {
    pub column: FocusHandle,
    pub card: FocusHandle,
}

impl StreamFocus {
    pub fn new(cx: &mut App) -> Self {
        Self { column: cx.focus_handle().tab_stop(false), card: cx.focus_handle().tab_stop(false) }
    }

    /// Whether the column or the open post itself (not a control on a card) has the keyboard.
    pub fn holds(&self, window: &Window) -> bool {
        self.column.is_focused(window) || self.card.is_focused(window)
    }

    /// Whether the keyboard is anywhere inside the stream.
    pub fn within(&self, window: &Window, cx: &App) -> bool {
        self.column.contains_focused(window, cx)
    }
}

/// The action a stream key dispatches ("." is the kit's own "open the context menu", which the
/// focused card answers with its post menu).
pub fn stream_action(key: StreamKey) -> Box<dyn Action> {
    match key {
        StreamKey::Next => Box::new(NextPost),
        StreamKey::Previous => Box::new(PreviousPost),
        StreamKey::Open => Box::new(OpenPost),
        StreamKey::Reply => Box::new(ReplyToPost),
        StreamKey::Like => Box::new(LikePost),
        StreamKey::Menu => Box::new(ShowContextMenu),
        StreamKey::Leave => Box::new(LeaveStream),
        StreamKey::LeaveBack => Box::new(LeaveStreamBack),
    }
}

/// `column` as the stream's focus home, answering the stream keys through `on_key`.
pub(super) fn with_stream_keys<E: InteractiveElement>(column: E, focus: StreamFocus, on_key: StreamKeyCallback) -> E {
    let key = |key: StreamKey| {
        let (focus, on_key) = (focus.clone(), on_key.clone());
        move |window: &mut Window, cx: &mut App| match focus.holds(window) {
            true => on_key(key, window, cx),
            false => cx.propagate(), // a control on a card (or its open menu) keeps its own keys
        }
    };
    let (next, previous, open, reply, like) = (key(StreamKey::Next), key(StreamKey::Previous), key(StreamKey::Open), key(StreamKey::Reply), key(StreamKey::Like));
    let (forward, back) = (leave(focus.clone(), true), leave(focus.clone(), false));
    column
        .track_focus(&focus.column)
        .key_context(STREAM_KEY_CONTEXT)
        .on_action(move |_: &NextPost, window, cx| next(window, cx))
        .on_action(move |_: &PreviousPost, window, cx| previous(window, cx))
        .on_action(move |_: &OpenPost, window, cx| open(window, cx))
        .on_action(move |_: &ReplyToPost, window, cx| reply(window, cx))
        .on_action(move |_: &LikePost, window, cx| like(window, cx))
        .on_action(move |_: &LeaveStream, window, cx| forward(window, cx))
        .on_action(move |_: &LeaveStreamBack, window, cx| back(window, cx))
}

/// Moves the keyboard to the first tab stop outside the stream, after it or before it.
fn leave(focus: StreamFocus, forward: bool) -> impl Fn(&mut Window, &mut App) {
    move |window, cx| {
        for _ in 0..LEAVE_LIMIT {
            if forward { window.focus_next(cx) } else { window.focus_prev(cx) }
            if !focus.within(window, cx) {
                return;
            }
        }
    }
}
