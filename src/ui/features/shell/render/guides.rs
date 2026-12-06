//! The center column's frame: its screen's guide card on top, and the entrance played when
//! another screen comes in.

use super::super::binder::Binder;
use super::super::view::AppView;
use crate::ui::motion::MotionExt;
use crate::ui::responsive::LayoutClass;
use gpui_kit::*;

impl AppView {
    /// The screen of the center column under its guide card.
    pub(in crate::ui::features::shell) fn center_panel(&self, bind: &Binder, class: LayoutClass) -> AnyElement {
        let card = self.center_guide().and_then(|screen| self.guide_card(screen, bind, class));
        let screen = div().flex_1().min_h_0().w_full().child(self.center_screen(bind, class));
        div().size_full().flex().flex_col().children(card).child(screen.slide_up(self.center_key(), &self.theme)).into_any_element()
    }

    /// Changes with the screen shown and the workspace, so each comes in with its entrance.
    fn center_key(&self) -> SharedString {
        match (self.forge.is_some(), self.center_guide()) {
            (true, _) => "center-forge".into(),
            (false, Some(screen)) => format!("center-{}-{}", screen.key(), self.workspaces.prefs.active).into(),
            (false, None) => format!("center-{:?}-{}", self.state.active_tab, self.workspaces.prefs.active).into(),
        }
    }
}
