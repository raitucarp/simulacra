//! The bar over the board: the canvas switcher (with its name), then Sticky, Group,
//! Arrange ▸, View ▸ and Export, with the coach marks that explain the shelf, connecting and
//! arranging.

use super::events::CanvasEvent;
use super::menus::{arrange_spec, canvases_menu, view_menu};
use super::panel::CanvasPanel;
use crate::ui::components::{icon_button, DevId};
use crate::ui::dev_ids;
use crate::ui::features::guides::{coach_mark, CoachMark};
use crate::ui::icons::LucideIcon;
use crate::ui::menus::{render_menu, MenuSpec};
use gpui_kit::base::Disableable;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::menu::DropdownMenu;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;
use rust_i18n::t;
use std::rc::Rc;

/// A small ghost button opening `menu`.
fn menu_button(id: &'static str, icon: LucideIcon, label: String, menu: MenuSpec) -> impl IntoElement {
    let menu = Rc::new(menu);
    Button::new(id).ghost().small().icon(Icon::new(icon)).label(label).dropdown_caret(true).dropdown_menu(move |popup, window, cx| render_menu(popup, &menu, window, cx))
}

impl CanvasPanel {
    fn tool(&self, id: &'static str, icon: LucideIcon, key: &str, cx: &mut Context<Self>, run: fn(&mut Self, &mut Context<Self>)) -> Button {
        Button::new(id).ghost().small().icon(Icon::new(icon)).label(t!(key).to_string()).on_click(cx.listener(move |this, _, _, cx| run(this, cx)))
    }

    /// Undo and Redo (U-07), greyed while there is no step to take.
    fn history_buttons(&self, cx: &mut Context<Self>) -> [Button; 2] {
        [
            icon_button(dev_ids::CANVAS_UNDO, LucideIcon::Undo2, t!("canvas.undo.undo").to_string()).disabled(!self.history.can_undo()).on_click(cx.listener(|this, _, _, cx| this.undo(cx))),
            icon_button(dev_ids::CANVAS_REDO, LucideIcon::Redo2, t!("canvas.undo.redo").to_string()).disabled(!self.history.can_redo()).on_click(cx.listener(|this, _, _, cx| this.redo(cx))),
        ]
    }

    /// The bar, as wide as the board.
    pub(super) fn render_toolbar(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = &self.theme;
        let panel = cx.entity().downgrade();
        let name = self.open().map_or_else(|| t!("canvas.menu.pick").to_string(), |canvas| canvas.name.to_string());
        let switcher = menu_button(dev_ids::CANVAS_SWITCHER, LucideIcon::Map, name, canvases_menu(self, &panel));
        let sticky = self.tool(dev_ids::CANVAS_STICKY, LucideIcon::StickyNote, "canvas.sticky.add", cx, |this, cx| {
            let at = this.centre_point();
            this.ask(cx, |_| CanvasEvent::AddSticky(at));
        });
        let group = self.tool(dev_ids::CANVAS_GROUP, LucideIcon::Shapes, "canvas.group.add", cx, |this, cx| this.add_group(this.centre_point(), cx));
        let arrange = menu_button(dev_ids::CANVAS_ARRANGE, LucideIcon::LayoutGrid, t!("canvas.arrange.title").to_string(), arrange_spec(&panel));
        let view = menu_button(dev_ids::CANVAS_VIEW, LucideIcon::Eye, t!("canvas.view").to_string(), view_menu(self, &panel));
        let export = self.tool(dev_ids::CANVAS_EXPORT, LucideIcon::Download, "canvas.export", cx, |this, cx| this.ask(cx, |_| CanvasEvent::Export));
        let open = self.open().is_some();
        let tools = div().flex().items_center().gap(theme.spacing_xs).children(self.history_buttons(cx)).child(sticky).child(group).children(coach_mark(CoachMark::CanvasConnect, theme)).child(arrange).children(coach_mark(CoachMark::CanvasArrange, theme)).child(view).child(export);
        div()
            .dev_id(dev_ids::CANVAS_TOOLBAR)
            .flex()
            .items_center()
            .gap(theme.control_gap)
            .px(theme.spacing_sm)
            .py(theme.spacing_xs)
            .bg(theme.bg_card)
            .border_b(theme.border_width_hairline)
            .border_color(theme.border)
            .child(switcher)
            .children(coach_mark(CoachMark::CanvasShelf, theme))
            .child(div().flex_1())
            .children(open.then_some(tools))
            .into_any_element()
    }
}
