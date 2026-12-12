//! The delete pane: first whether the network's content moves to another network or goes with
//! it, then the network's name typed to confirm. It goes to the Trash, where it can be put
//! back for the keeping period.

use super::draft::DeleteDraft;
use super::list::NetworkRow;
use super::merge::name_of;
use super::parts::{section, target_pick};
use super::sheet::NetworkInputs;
use super::{tr, NetworksEvent};
use crate::domain::trash::KEEP_DAYS;
use crate::theme::ThemeTokens;
use crate::ui::components::{chip_row, choice_chip};
use crate::ui::dev_ids;
use crate::ui::features::data::{sheet_hint, sheet_notice, DataAction, DataEvent};
use crate::ui::icons::LucideIcon;
use gpui_kit::component::input::Input;
use gpui_kit::*;

fn content_choice(draft: &DeleteDraft, holds: &str, on_event: &DataAction, theme: &ThemeTokens) -> Div {
    let chip = |id: &'static str, label: String, keep: bool| {
        let on_event = on_event.clone();
        choice_chip(id, &label, draft.keep_content == keep, theme, move |window, cx| on_event(DataEvent::Networks(NetworksEvent::KeepContent(keep)), window, cx))
    };
    let chips = chip_row(theme).child(chip(dev_ids::NETWORKS_KEEP_CONTENT, tr("networks.keep_content"), true)).child(chip(dev_ids::NETWORKS_DROP_CONTENT, tr("networks.drop_content"), false));
    section(tr("networks.its_content"), theme).child(sheet_hint(holds.to_string(), theme)).child(chips)
}

/// The pane; `empty` when the network holds nothing (no choice is asked then).
pub(super) fn delete_body(draft: &DeleteDraft, rows: &[NetworkRow], inputs: &NetworkInputs, empty: bool, on_event: &DataAction, theme: &ThemeTokens) -> Div {
    let name = name_of(rows, Some(&draft.id));
    let holds = rows.iter().find(|row| row.id == draft.id).map(|row| row.holds.clone()).unwrap_or_default();
    let choice = (!empty).then(|| content_choice(draft, &holds, on_event, theme));
    let target = (!empty && draft.keep_content).then(|| target_pick(rows, &draft.id, draft.target.as_ref(), on_event, theme));
    let warning = (!empty && !draft.keep_content).then(|| sheet_notice(LucideIcon::Trash, tr("networks.drop_warning"), theme.warning, theme));
    let confirm = section(rust_i18n::t!("networks.type_name", name = name).to_string(), theme).child(Input::new(&inputs.confirm));
    div()
        .children(choice)
        .children(target)
        .children(warning)
        .child(confirm)
        .child(sheet_hint(crate::i18n::t_count("networks.trash_note", KEEP_DAYS as usize), theme))
}
