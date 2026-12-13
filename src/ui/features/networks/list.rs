//! The list: one card per network with its name, description, what it holds and when it was
//! last opened, and its actions (open, rename, move content, merge, delete).

use super::parts::card;
use super::{send, tr, NetworksEvent};
use crate::domain::NetworkId;
use crate::state::NetworkRefusal;
use crate::theme::ThemeTokens;
use crate::ui::dev_ids;
use crate::ui::features::data::DataAction;
use crate::ui::icons::LucideIcon;
use gpui_kit::base::Disableable;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;

/// Lines of a description shown before it is cut.
const DESCRIPTION_LINES: usize = 2;

/// One network as the list shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkRow {
    pub id: NetworkId,
    pub name: String,
    pub description: String,
    /// "12 posts · 2 canvases · 4 agents · 3 documents", or that it is empty.
    pub holds: String,
    /// "Open now", "Last opened 3 days ago" or "Not opened yet".
    pub last_used: String,
    pub is_open: bool,
    pub refusal: Option<NetworkRefusal>,
}

fn action(id: &'static str, network: &NetworkId, icon: LucideIcon, label: &str, event: NetworksEvent, on_event: &DataAction) -> Button {
    Button::new(SharedString::from(format!("{id}-{network}"))).ghost().xsmall().icon(Icon::new(icon)).label(tr(label)).on_click(send(on_event, event))
}

fn actions(row: &NetworkRow, on_event: &DataAction, theme: &ThemeTokens) -> Div {
    let id = &row.id;
    let kept = row.refusal.is_some();
    let open = (!row.is_open).then(|| action(dev_ids::NETWORKS_SWITCH, id, LucideIcon::ArrowRight, "networks.open", NetworksEvent::Switch(id.clone()), on_event));
    div()
        .flex()
        .flex_wrap()
        .gap(theme.control_gap)
        .children(open)
        .child(action(dev_ids::NETWORKS_EDIT, id, LucideIcon::Pencil, "networks.rename", NetworksEvent::Edit(id.clone()), on_event))
        .child(action(dev_ids::NETWORKS_MOVE, id, LucideIcon::FolderInput, "networks.move", NetworksEvent::Move(id.clone()), on_event).disabled(row.refusal == Some(NetworkRefusal::Only)))
        .child(action(dev_ids::NETWORKS_MERGE, id, LucideIcon::Merge, "networks.merge", NetworksEvent::Merge(id.clone()), on_event).disabled(kept))
        .child(action(dev_ids::NETWORKS_DELETE, id, LucideIcon::Trash, "networks.delete", NetworksEvent::Delete(id.clone()), on_event).disabled(kept))
}

/// Why the network can't be deleted, as a muted line.
fn refusal_line(refusal: NetworkRefusal) -> String {
    tr(match refusal {
        NetworkRefusal::Open => "networks.kept_open",
        NetworkRefusal::Only => "networks.kept_only",
    })
}

fn row(row: &NetworkRow, on_event: &DataAction, theme: &ThemeTokens) -> Div {
    let badge = row.is_open.then(|| div().text_size(theme.font_size_2xs).font_weight(FontWeight::SEMIBOLD).text_color(theme.accent_brand_text).child(tr("networks.open_badge")));
    let title = div()
        .flex()
        .items_center()
        .gap(theme.inline_gap)
        .child(Icon::new(LucideIcon::Network).size(theme.icon_size_sm).text_color(theme.text_muted))
        .child(div().flex_1().min_w_0().truncate().text_size(theme.font_size_sm).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(row.name.clone()))
        .children(badge);
    let description = (!row.description.is_empty()).then(|| div().text_size(theme.font_size_xs).line_clamp(DESCRIPTION_LINES).text_ellipsis().text_color(theme.text_secondary).child(row.description.clone()));
    let muted = |text: String| div().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(text);
    card(theme)
        .child(title)
        .children(description)
        .child(muted(format!("{} · {}", row.holds, row.last_used)))
        .children(row.refusal.map(|refusal| muted(refusal_line(refusal))))
        .child(actions(row, on_event, theme))
}

/// Every network's card.
pub(super) fn list_body(rows: &[NetworkRow], on_event: &DataAction, theme: &ThemeTokens) -> Div {
    div().flex().flex_col().gap(theme.spacing_xs).children(rows.iter().map(|item| row(item, on_event, theme)))
}
