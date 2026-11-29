//! Stable element ids for the developer API (WS1, U1.9): [`DevId::dev_id`] gives an element an
//! id from `crate::ui::dev_ids` and registers it with gpui-base's element registry, so
//! `ui.find`, `snapshot.element` and `input.*` can target it by name. Without the `dev-api`
//! feature the registration compiles to nothing and the element keeps its exact type.

use gpui_kit::base::ObservedElement;
use gpui_kit::{Div, ElementId, InteractiveElement, Stateful, TestSupportExt};

/// Gives an element a registered, stable id.
pub trait DevId: Sized {
    /// `self` with `id`, observed by the element registry.
    fn dev_id(self, id: impl Into<ElementId>) -> ObservedElement<Stateful<Self>>;
}

impl DevId for Div {
    fn dev_id(self, id: impl Into<ElementId>) -> ObservedElement<Stateful<Div>> {
        self.id(id).test_support()
    }
}

/// Registers an element that already has its id.
pub fn observed(element: Stateful<Div>) -> ObservedElement<Stateful<Div>> {
    element.test_support()
}
