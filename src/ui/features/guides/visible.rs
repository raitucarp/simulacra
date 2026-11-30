//! Whether guides show at all: a render-side switch like the interface clock, so a "?" needs no
//! state passed to it. The shell sets it at startup and on a change of the preference.

use std::cell::Cell;

thread_local! {
    static VISIBLE: Cell<bool> = const { Cell::new(true) };
}

/// Shows or hides the "?" marks of this (the UI) thread.
pub fn set_guides_visible(visible: bool) {
    VISIBLE.with(|state| state.set(visible));
}

/// Whether the "?" marks show.
pub fn guides_visible() -> bool {
    VISIBLE.with(Cell::get)
}
