//! Focus goes back to what opened an overlay (U-27). The shell counts its open overlays (sheets,
//! drawers, dialogs, the writing window) every frame. When one opens, the control that had the
//! keyboard just before is remembered; when it closes and the keyboard was left on the closed
//! overlay or on the window itself, that control gets it back. An overlay that closes by moving
//! the keyboard somewhere on purpose (a palette command opening a page) keeps that choice.

use gpui_kit::{App, FocusHandle, WeakFocusHandle, Window};

/// What the overlay count did since the last frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step<T> {
    Same,
    Opened,
    /// One or more closed; the opener of the lowest of them (if it was known).
    Closed(Option<T>),
}

/// The opener of each open overlay, lowest first, and what had the keyboard last.
#[derive(Debug, Clone)]
pub struct Openers<T> {
    stack: Vec<Option<T>>,
    last: Option<T>,
}

impl<T> Default for Openers<T> {
    fn default() -> Self {
        Self { stack: Vec::new(), last: None }
    }
}

impl<T: Clone> Openers<T> {
    /// Takes this frame's count of open overlays and what has the keyboard now; an overlay that
    /// just opened remembers that (or, if unknown, what had it last).
    pub fn track(&mut self, depth: usize, now: Option<T>) -> Step<T> {
        if depth > self.stack.len() {
            let opener = now.or_else(|| self.last.clone());
            self.stack.resize(depth, opener);
            return Step::Opened;
        }
        if depth < self.stack.len() {
            return Step::Closed(self.stack.drain(depth..).next().flatten());
        }
        Step::Same
    }

    /// Notes what has the keyboard now (nothing known keeps the last).
    pub fn note(&mut self, focused: Option<T>) {
        if focused.is_some() {
            self.last = focused;
        }
    }

    /// What had the keyboard at the last frame.
    pub fn last(&self) -> Option<&T> {
        self.last.as_ref()
    }
}

/// [`Openers`] of focus handles, kept by the shell and by panels with a drawer.
#[derive(Default)]
pub struct FocusReturn(Openers<WeakFocusHandle>);

impl FocusReturn {
    /// Call once per frame with the number of open overlays and, for the shell, the window's own
    /// focus (where the keyboard lands when an overlay takes it along).
    pub fn sync(&mut self, depth: usize, home: Option<&FocusHandle>, window: &mut Window, cx: &mut App) {
        let now = window.focused(cx).map(|handle| handle.downgrade());
        if let Step::Closed(opener) = self.0.track(depth, now.clone()) {
            let stranded = home.is_some_and(|home| home.is_focused(window)) || self.0.last().and_then(WeakFocusHandle::upgrade).is_some_and(|last| last.is_focused(window));
            if let Some(opener) = opener.and_then(|weak| weak.upgrade()).filter(|_| stranded) {
                window.focus(&opener, cx);
                return self.0.note(Some(opener.downgrade()));
            }
        }
        self.0.note(now);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_overlay_remembers_what_had_the_keyboard_when_it_opened() {
        let mut openers = Openers::default();
        openers.note(Some("stream"));
        assert_eq!(openers.track(1, Some("button")), Step::Opened);
        openers.note(Some("field in the sheet"));
        assert_eq!(openers.track(1, Some("field in the sheet")), Step::Same);
        assert_eq!(openers.track(0, None), Step::Closed(Some("button")));
    }

    #[test]
    fn an_unknown_focus_on_opening_falls_back_to_the_last_one() {
        let mut openers = Openers::default();
        openers.note(Some("button"));
        openers.track(1, None);
        assert_eq!(openers.track(0, None), Step::Closed(Some("button")));
    }

    #[test]
    fn stacked_overlays_give_back_in_turn() {
        let mut openers = Openers::default();
        openers.track(1, Some("stream"));
        openers.track(2, Some("composer"));
        assert_eq!(openers.track(1, None), Step::Closed(Some("composer")));
        assert_eq!(openers.track(0, None), Step::Closed(Some("stream")));
    }

    #[test]
    fn closing_two_at_once_returns_to_the_first_opener() {
        let mut openers = Openers::default();
        openers.track(1, Some("stream"));
        openers.track(2, Some("palette"));
        assert_eq!(openers.track(0, None), Step::Closed(Some("stream")));
    }

    #[test]
    fn nothing_known_keeps_the_last_focus() {
        let mut openers = Openers::default();
        openers.note(Some("button"));
        openers.note(None);
        assert_eq!(openers.last(), Some(&"button"));
        assert_eq!(Openers::<&str>::default().track(0, None), Step::Same);
    }
}
