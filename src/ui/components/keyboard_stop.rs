//! Keyboard reachability for custom controls (U-24): a tab stop with the theme's focus ring
//! (shown only while navigating by keyboard) that runs its action on Enter / Space, and
//! [`KeyboardStop::pressable`], which also names the control for screen readers and wires the
//! click, so mouse, keyboard and assistive technology all press it the same way.
//!
//! `tests/focus_stops.rs` fails on a new custom element that takes `.on_click(` without one.

use crate::theme::ThemeTokens;
use gpui_kit::*;
use std::rc::Rc;

/// A shared callback without arguments: what a control does when pressed.
pub type Activate = Rc<dyn Fn(&mut Window, &mut App)>;

/// Keys that press the focused control.
pub const ACTIVATE_KEYS: [&str; 2] = ["enter", "space"];

/// How much of a card's text names it for screen readers (a post card, a quote).
pub const NAME_EXCERPT_CHARS: usize = 80;

/// The accessible name of a card that shows `text`: its first [`NAME_EXCERPT_CHARS`] characters.
pub fn spoken_excerpt(text: &str) -> String {
    text.chars().take(NAME_EXCERPT_CHARS).collect()
}

/// Tab order of custom controls: document order, like the kit's own widgets.
const TAB_ORDER: isize = 0;

/// The focus ring as an inset band along the element's edge (painted over its background, so
/// translucent fills never tint, and never clipped by a scrolling parent).
pub fn focus_ring_shadow(theme: &ThemeTokens) -> Vec<BoxShadow> {
    vec![BoxShadow::new(Pixels::ZERO, Pixels::ZERO, theme.focus_ring.into()).spread_radius(theme.focus_ring_width).inset()]
}

/// Whether `event` is a plain Enter / Space press (no modifier held).
pub fn is_activation(event: &KeyDownEvent) -> bool {
    let keystroke = &event.keystroke;
    !keystroke.modifiers.modified() && ACTIVATE_KEYS.contains(&keystroke.key.as_str())
}

/// Focus-ring styling and Enter / Space activation for any stateful element.
pub trait KeyboardStop: StatefulInteractiveElement + Styled + Sized {
    /// Shows the focus ring while this element (tracking its own or a given focus handle)
    /// has keyboard focus.
    fn focus_ring(self, theme: &ThemeTokens) -> Self {
        let (color, ring) = (theme.focus_ring, focus_ring_shadow(theme));
        self.focus_visible(move |style| style.border_color(color).shadow(ring))
    }

    /// Makes the element a tab stop (in document order) with the focus ring.
    fn tab_stop_ring(self, theme: &ThemeTokens) -> Self {
        self.tab_index(TAB_ORDER).focus_ring(theme)
    }

    /// Makes the element a tab stop with the focus ring; Enter / Space run `on_activate`.
    fn keyboard_stop(self, theme: &ThemeTokens, on_activate: Activate) -> Self {
        self.tab_stop_ring(theme).on_key_down(move |event: &KeyDownEvent, window, cx| {
            if is_activation(event) {
                cx.stop_propagation();
                on_activate(window, cx);
            }
        })
    }

    /// A complete custom button: a tab stop with the focus ring, announced as a button named
    /// `label`, pressed by a click (which never reaches the card under it) or Enter / Space.
    fn pressable(self, theme: &ThemeTokens, label: impl Into<SharedString>, on_activate: Activate) -> Self {
        let on_click = on_activate.clone();
        self.role(Role::Button).aria_label(label).keyboard_stop(theme, on_activate).on_click(move |_, window, cx| {
            cx.stop_propagation();
            on_click(window, cx);
        })
    }
}

impl<E: StatefulInteractiveElement + Styled + Sized> KeyboardStop for E {}
