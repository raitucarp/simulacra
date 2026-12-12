//! The statements in display order: each row shows its role, text, cited post and standing;
//! drag a row by its handle onto another to move it there, or press Move up / Move down or
//! Alt+↑ / Alt+↓ on it (P15; the order sets the canvas order within each tier); click a row,
//! or press Enter on it, to edit it.

use super::super::labels::{role_colour, role_label, standing_colour, standing_icon, tr};
use super::{ArgumentEvent, ArgumentPanel, ArgumentThread};
use crate::domain::thinking::argument::{ArgNode, Standing};
use crate::theme::ThemeTokens;
use crate::ui::components::{move_buttons, Activate, KeyboardStop, MoveRow, MoveTargets, ReorderRow};
use crate::ui::icons::LucideIcon;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;

const ROW_ID: &str = "argument-row";
const SOURCE_ID: &str = "argument-row-source";
/// The list key of the statements (P15).
const ARGUMENT_LIST: &str = "argument-statements";

/// The row being dragged, and its preview under the pointer.
#[derive(Clone)]
pub struct DraggedNode {
    pub id: String,
    pub text: String,
    pub theme: ThemeTokens,
}

impl Render for DraggedNode {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let theme = &self.theme;
        div()
            .max_w(theme.thinking_chip_width)
            .px(theme.spacing_sm)
            .py(theme.spacing_xs)
            .rounded(theme.radius_md)
            .bg(theme.bg_elevated)
            .border(theme.border_width_hairline)
            .border_color(theme.accent_brand)
            .text_size(theme.font_size_2xs)
            .text_color(theme.text_primary)
            .truncate()
            .child(self.text.clone())
    }
}

impl ArgumentPanel {
    pub(super) fn render_list(&self, thread: &ArgumentThread, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let title = div().text_size(theme.font_size_2xs).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_muted).child(tr("thinking.argument.statements"));
        let count = thread.map.nodes.len();
        let rows = thread.map.nodes.iter().enumerate().map(|(i, node)| {
            let standing = self.report.standing.get(i).copied().unwrap_or(Standing::Undecided);
            let source = thread.posts.iter().position(|(id, _)| *id == node.source);
            let (targets, on_move) = (MoveTargets::flat(i, count), self.move_row(node.id.clone(), cx));
            let row = self.row(i, node, standing, source, (targets, &on_move), cx);
            ReorderRow { list: ARGUMENT_LIST, index: i, targets, row, on_move, menu: None, label: node.text.clone().into(), theme: theme.clone() }
        });
        div().w_full().flex().flex_col().gap(theme.spacing_3xs).child(title).children(rows)
    }

    /// Move up / Move down of the statement `id`.
    fn move_row(&self, id: String, cx: &mut Context<Self>) -> MoveRow {
        let panel = cx.entity().downgrade();
        std::rc::Rc::new(move |index, up, _, cx| {
            let to = if up { index.saturating_sub(1) } else { index + 1 };
            let _ = panel.update(cx, |panel, cx| panel.move_node(id.clone(), to, cx));
        })
    }

    /// Runs `act` on the panel, as a click or Enter / Space.
    fn activate(&self, cx: &mut Context<Self>, act: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static) -> Activate {
        let panel = cx.entity().downgrade();
        std::rc::Rc::new(move |window, cx| {
            let _ = panel.update(cx, |panel, cx| act(panel, window, cx));
        })
    }

    fn row(&self, index: usize, node: &ArgNode, standing: Standing, source: Option<usize>, (targets, on_move): (MoveTargets, &MoveRow), cx: &mut Context<Self>) -> Stateful<Div> {
        let theme = &self.theme;
        let dragged = DraggedNode { id: node.id.clone(), text: node.text.clone(), theme: theme.clone() };
        let (selected, tint) = (self.edited_id() == Some(node.id.as_str()), theme.accent_brand_subtle);
        let handle = div().flex_none().text_color(theme.text_muted).cursor_grab().child(Icon::new(LucideIcon::GripVertical).size(theme.icon_size_xs));
        let role = div().flex_none().w(theme.thinking_handle_width).flex().items_center().gap(theme.spacing_xs).child(div().flex_none().size(theme.insights_swatch_size).rounded(theme.radius_full).bg(role_colour(node.role, theme))).child(div().truncate().text_color(theme.text_muted).child(role_label(node.role)));
        let cited = source.map(|at| self.source_link(index, at, node, cx));
        let mark = Icon::new(standing_icon(standing)).flex_none().size(theme.icon_size_xs).text_color(standing_colour(standing, theme));
        let moves = move_buttons(ARGUMENT_LIST, "argument-move", index, targets, on_move).map(|button| button.xsmall());
        div()
            .id(ElementId::NamedInteger(ROW_ID.into(), index as u64))
            .w_full()
            .flex()
            .items_center()
            .gap(theme.spacing_xs)
            .px(theme.spacing_xs)
            .py(theme.spacing_3xs)
            .rounded(theme.radius_sm)
            .border(theme.border_width_hairline)
            .border_color(if selected { theme.accent_brand_border } else { theme.bg_transparent })
            .text_size(theme.font_size_2xs)
            .hover(|row| row.bg(theme.hover_bg))
            .on_drag(dragged, |dragged, _, _, cx| cx.new(|_| dragged.clone()))
            .drag_over::<DraggedNode>(move |row, _, _, _| row.bg(tint))
            .on_drop(cx.listener(move |panel, dragged: &DraggedNode, _, cx| panel.move_node(dragged.id.clone(), index, cx)))
            .pressable(theme, node.text.clone(), self.activate(cx, move |panel, window, cx| panel.pick_node(index, window, cx)))
            .child(handle)
            .child(role)
            .child(div().flex_1().min_w_0().truncate().text_color(theme.text_primary).child(node.text.clone()))
            .children(cited)
            .children(moves)
            .child(mark)
    }

    /// "P2": opens the post the statement cites.
    fn source_link(&self, index: usize, at: usize, node: &ArgNode, cx: &mut Context<Self>) -> Stateful<Div> {
        let theme = &self.theme;
        let post = node.source.clone();
        div()
            .id(ElementId::NamedInteger(SOURCE_ID.into(), index as u64))
            .flex_none()
            .px(theme.spacing_xs)
            .rounded(theme.radius_sm)
            .bg(theme.hover_bg)
            .text_color(theme.text_secondary)
            .cursor_pointer()
            .pressable(theme, format!("P{}", at + 1), self.activate(cx, move |panel, _, cx| panel.request(ArgumentEvent::OpenPost(post.clone()), cx)))
            .child(format!("P{}", at + 1))
    }
}

