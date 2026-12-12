//! P15 (U-26): ordering lists without dragging. [`ReorderRow`] makes a row of an ordered list
//! a tab stop whose Alt+↑ / Alt+↓ (the central keymap's Move up / Move down) move it, and
//! [`move_buttons`] are the same two moves as buttons. After a move the keyboard follows the
//! row to its new place, so pressing again keeps moving the same item.

use crate::theme::ThemeTokens;
use crate::ui::components::{icon_button, KeyboardStop};
use crate::ui::icons::LucideIcon;
use crate::ui::keymap::{Reach, ReachKey, REORDER_KEY_CONTEXT};
use gpui_kit::base::Disableable;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::{ContextMenuExt, PopupMenu};
use gpui_kit::*;
use rust_i18n::t;
use std::collections::HashMap;
use std::rc::Rc;

/// Moves the row at an index one place up (`true`) or down.
pub type MoveRow = Rc<dyn Fn(usize, bool, &mut Window, &mut App)>;
/// A row's right-click (and Shift+F10) menu.
pub type RowMenu = Rc<dyn Fn(PopupMenu, &mut Window, &mut Context<PopupMenu>) -> PopupMenu>;

/// The focus handle of each row of each list, by list and place, made when first asked for.
#[derive(Default)]
struct RowFocus(HashMap<(&'static str, usize), FocusHandle>);

impl Global for RowFocus {}

fn row_focus(list: &'static str, index: usize, cx: &mut App) -> FocusHandle {
    if let Some(handle) = cx.try_global::<RowFocus>().and_then(|rows| rows.0.get(&(list, index))) {
        return handle.clone();
    }
    let handle = cx.focus_handle().tab_stop(true);
    cx.default_global::<RowFocus>().0.insert((list, index), handle.clone());
    handle
}

/// Where a row starts after moving up and after moving down (`None`: it cannot).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MoveTargets {
    pub up: Option<usize>,
    pub down: Option<usize>,
}

impl MoveTargets {
    /// The targets of row `index` of a flat list of `count` rows.
    pub fn flat(index: usize, count: usize) -> Self {
        Self { up: index.checked_sub(1), down: (index + 1 < count).then_some(index + 1) }
    }
}

/// Moves row `index` of `list` up or down to `to`, and gives it the keyboard there.
fn move_and_follow(list: &'static str, index: usize, up: bool, to: usize, on_move: &MoveRow, window: &mut Window, cx: &mut App) {
    on_move(index, up, window, cx);
    let handle = row_focus(list, to, cx);
    window.focus(&handle, cx);
}

/// A row of the ordered list `list`, at `index`.
#[derive(IntoElement)]
pub struct ReorderRow {
    pub list: &'static str,
    pub index: usize,
    pub targets: MoveTargets,
    pub row: Stateful<Div>,
    pub on_move: MoveRow,
    pub menu: Option<RowMenu>,
    pub label: SharedString,
    pub theme: ThemeTokens,
}

impl RenderOnce for ReorderRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = row_focus(self.list, self.index, cx);
        let (list, index, targets, on_move) = (self.list, self.index, self.targets, self.on_move);
        let row = crate::ui::components::observed(self.row).track_focus(&focus).focus_ring(&self.theme).key_context(REORDER_KEY_CONTEXT).aria_label(self.label).on_action(move |action: &Reach, window, cx| {
            match (action.0, targets.up, targets.down) {
                (ReachKey::MoveUp, Some(to), _) => move_and_follow(list, index, true, to, &on_move, window, cx),
                (ReachKey::MoveDown, _, Some(to)) => move_and_follow(list, index, false, to, &on_move, window, cx),
                _ => cx.propagate(),
            }
        });
        match self.menu {
            Some(menu) => row.context_menu(move |popup, window, cx| menu(popup, window, cx)).into_any_element(),
            None => row.into_any_element(),
        }
    }
}

/// Move up and Move down as icon buttons for row `index` of `list` (greyed at the ends); ids
/// are `{prefix}-up-{index}` and `{prefix}-down-{index}`.
pub fn move_buttons(list: &'static str, prefix: &str, index: usize, targets: MoveTargets, on_move: &MoveRow) -> [Button; 2] {
    let button = |up: bool, to: Option<usize>| {
        let (direction, icon, key) = if up { ("up", LucideIcon::ArrowUp, "keymap.target.move_up") } else { ("down", LucideIcon::ArrowDown, "keymap.target.move_down") };
        let on_move = on_move.clone();
        icon_button(SharedString::from(format!("{prefix}-{direction}-{index}")), icon, t!(key).to_string()).disabled(to.is_none()).on_click(move |_, window, cx| {
            if let Some(to) = to {
                move_and_follow(list, index, up, to, &on_move, window, cx);
            }
        })
    };
    [button(true, targets.up), button(false, targets.down)]
}
