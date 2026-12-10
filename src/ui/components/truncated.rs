//! User content cut to one line (U-43): a name or title that does not fit ends in an ellipsis,
//! and the whole text stays reachable as a tooltip and as the element's accessible name.

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::*;

/// `text` on one line, cut with an ellipsis when it does not fit; resting the pointer on it
/// shows all of it, and screen readers read all of it. Style the text as usual.
pub fn truncated(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Stateful<Div> {
    let text = text.into();
    let tip = text.clone();
    div()
        .id(id)
        .min_w_0()
        .truncate()
        .role(Role::Label)
        .aria_label(text.clone())
        .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
        .child(text)
}
