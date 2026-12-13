//! The floating layers over the columns, in paint order. Those that take the keyboard (sheets,
//! drawers, dialogs, the writing window) are counted each frame, so that closing one gives the
//! keyboard back to what opened it (U-27).

use super::super::binder::Binder;
use super::super::view::AppView;
use crate::ui::responsive::LayoutClass;
use gpui_kit::*;

/// A layer that takes the keyboard while open.
const TAKES_FOCUS: bool = true;
/// A layer that only shows something (a pill, a hint, a celebration).
const SHOWS: bool = false;

fn any(element: Option<impl IntoElement>) -> Option<AnyElement> {
    element.map(IntoElement::into_any_element)
}

impl AppView {
    /// Every open layer; focus goes back to an overlay's opener once it closes.
    pub(super) fn layers(&mut self, bind: &Binder, class: LayoutClass, window: &mut Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let layers = self.stacked(bind, class, cx);
        let depth = layers.iter().filter(|(takes_focus, _)| *takes_focus).count();
        let palette = &mut self.palette;
        palette.focus_return.sync(depth, Some(&palette.shell_focus), window, cx);
        layers.into_iter().map(|(_, layer)| layer).collect()
    }

    fn stacked(&self, bind: &Binder, class: LayoutClass, cx: &App) -> Vec<(bool, AnyElement)> {
        [
            (TAKES_FOCUS, any(self.right_drawer(bind, class))),
            (TAKES_FOCUS, any(self.settings_modal(bind, class, cx))),
            (TAKES_FOCUS, any(self.workspace_popover(bind))),
            (TAKES_FOCUS, any(self.workspace_rename(bind))),
            (TAKES_FOCUS, any(self.composer_modal_view(cx))),
            (TAKES_FOCUS, any(self.text_studio_panel(bind, cx))), // the Text studio docks right, over the editor too
            (TAKES_FOCUS, any(self.welcome_overlay(bind))),
            (SHOWS, any(self.indexing_indicator(bind))),
            (SHOWS, any(self.job_pills())), // U-12, U-10
            (SHOWS, self.history.jump.as_ref().map(|jump| crate::ui::features::history::render_jump_pill(jump, &self.theme))), // P17: "Moved to Think"
            (TAKES_FOCUS, any(self.similar_sheet(bind))),
            (TAKES_FOCUS, any(self.post_actions_sheet(bind))),
            (TAKES_FOCUS, any(self.atomic_sheet_overlay(bind))),
            (TAKES_FOCUS, any(self.image_ideas_sheet(bind))),
            (TAKES_FOCUS, any(self.conjure_sheet(bind))),
            (TAKES_FOCUS, any(self.palette.palette.clone())),
            (TAKES_FOCUS, any(self.shortcut_sheet(bind))),
            (TAKES_FOCUS, any(self.import_sheet(bind, cx))),
            (TAKES_FOCUS, any(self.capture_box(bind))),
            (SHOWS, any(self.paste_chip(bind))), // U-08: a paste waits for Save or Dismiss
            (TAKES_FOCUS, any(self.learn_sheet(cx))),
            (SHOWS, any(self.drop_hint(cx))),
            (TAKES_FOCUS, any(self.lightbox(bind))), // sb F2
            (TAKES_FOCUS, self.data_overlay(bind)),
            (TAKES_FOCUS, any(self.unlock_overlay(bind))), // X4
            (SHOWS, any(self.celebration_layer(cx))), // WS4
        ]
        .into_iter()
        .filter_map(|(takes_focus, layer)| layer.map(|layer| (takes_focus, layer)))
        .collect()
    }
}
