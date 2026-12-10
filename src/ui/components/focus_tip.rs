//! Tooltips on keyboard focus (U-25). The kit shows a tooltip only while the pointer rests on
//! its trigger, so someone moving with Tab never sees what an icon-only control is called.
//! [`FocusTip`] keeps a focus handle in keyed element state, hands it to the control it wraps,
//! and while that control holds keyboard focus draws the kit's own tooltip just under it.

use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use std::sync::Arc;

/// Builds the wrapped control around the focus handle it must track.
type BuildControl = Box<dyn FnOnce(&FocusHandle) -> AnyElement>;

/// Suffix of the keyed state that holds the control's focus handle.
const HANDLE_KEY: &str = "focus-tip";

/// The handle is a tab stop in document order: a tracked handle brings its own tab settings,
/// so the control's `tab_index` does not apply to it.
const TAB_ORDER: isize = 0;

/// A control whose `label` also shows as a tooltip while it has keyboard focus.
#[derive(IntoElement)]
pub struct FocusTip {
    id: ElementId,
    label: SharedString,
    build: BuildControl,
}

/// Wraps the control `build` makes; it must `track_focus` the handle it is given. `id` must be
/// unique where the control is drawn (the control's own id is a good choice).
pub fn focus_tip(id: impl Into<ElementId>, label: impl Into<SharedString>, build: impl FnOnce(&FocusHandle) -> AnyElement + 'static) -> FocusTip {
    FocusTip { id: id.into(), label: label.into(), build: Box::new(build) }
}

impl RenderOnce for FocusTip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let key = ElementId::NamedChild(Arc::new(self.id), HANDLE_KEY.into());
        let handle = window.use_keyed_state(key, cx, |_, cx| cx.focus_handle().tab_stop(true).tab_index(TAB_ORDER)).read(cx).clone();
        let shown = handle.is_focused(window) && window.last_input_was_keyboard();
        let label = self.label;
        div().relative().flex_none().child((self.build)(&handle)).when(shown, move |wrapper| {
            let tip = Tooltip::new(label).build(window, cx);
            wrapper.child(div().absolute().top_full().left_0().child(deferred(anchored().snap_to_window().child(tip))))
        })
    }
}
