//! The view menu on the cadence card: every view, the current one ticked.

use crate::ui::components::NamedButton;
use crate::domain::preferences::{CadenceView, Choice};
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use crate::ui::menus::{render_menu, MenuItem, MenuSpec, MenuText};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::menu::DropdownMenu;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::{Anchor, AnyElement, App, IntoElement, Window};
use rust_i18n::t;
use std::rc::Rc;

/// Shows the cadence as the picked view.
pub type PickCadenceView = Rc<dyn Fn(CadenceView, &mut Window, &mut App)>;

const fn icon(view: CadenceView) -> LucideIcon {
    match view {
        CadenceView::Grid => LucideIcon::LayoutGrid,
        CadenceView::Forest => LucideIcon::Sprout,
        CadenceView::Garden => LucideIcon::Sun,
        CadenceView::Skyline => LucideIcon::ChartColumn,
        CadenceView::Constellation => LucideIcon::Sparkles,
        CadenceView::Rings => LucideIcon::Target,
    }
}

const fn label_key(view: CadenceView) -> &'static str {
    match view {
        CadenceView::Grid => "prefs.option.cadence_view.grid",
        CadenceView::Forest => "prefs.option.cadence_view.forest",
        CadenceView::Garden => "prefs.option.cadence_view.garden",
        CadenceView::Skyline => "prefs.option.cadence_view.skyline",
        CadenceView::Constellation => "prefs.option.cadence_view.constellation",
        CadenceView::Rings => "prefs.option.cadence_view.rings",
    }
}

/// The menu with `current` ticked.
pub fn view_menu_spec(current: CadenceView, on_pick: &PickCadenceView) -> MenuSpec {
    MenuSpec::of(CadenceView::ALL.iter().map(|view| {
        let (on_pick, view) = (on_pick.clone(), *view);
        MenuItem::new(format!("cadence.{}", view.key()), MenuText::key(label_key(view))).icon(icon(view)).checked(view == current).on_click(move |window, cx| on_pick(view, window, cx))
    }))
}

/// The button that opens the menu.
pub(in crate::ui::features::sidebar_right) fn render_view_picker(current: CadenceView, on_pick: PickCadenceView) -> AnyElement {
    Button::new(dev_ids::CADENCE_VIEW_PICKER)
        .ghost()
        .compact()
        .small()
        .icon(Icon::new(icon(current)))
        .named(t!("cadence.pick_view").to_string())
        .dropdown_menu_with_anchor(Anchor::TopRight, move |menu, window, cx| render_menu(menu, &view_menu_spec(current, &on_pick), window, cx))
        .into_any_element()
}
