//! A rule card's menu: edit it, quote it, see its version history, file it in a collection (a
//! nested list), delete it.

use super::list::RuleRow;
use super::{send, RulesAction, RulesEvent};
use crate::domain::document::CollectionId;
use crate::ui::icons::LucideIcon;
use crate::ui::menus::{MenuItem, MenuSection, MenuSpec, MenuText, Submenu};

/// "File in a collection": each collection, ticked when it holds the rule (a click files or
/// unfiles it), then "New collection…".
fn file_submenu(row: &RuleRow, collections: &[(CollectionId, String)], on_event: &RulesAction) -> Submenu {
    let toggles = collections.iter().map(|(id, name)| {
        let filed = row.filed.contains(id);
        let event = if filed { RulesEvent::Unfile(row.id.clone(), id.clone()) } else { RulesEvent::File(row.id.clone(), id.clone()) };
        MenuItem::new(format!("rule.file.{id}"), MenuText::plain(name.clone())).icon(LucideIcon::Folder).checked(filed).on_click(send(on_event, event))
    });
    let new = MenuItem::new("rule.file.new", MenuText::key("data.menu.new_collection")).icon(LucideIcon::FolderPlus).on_click(send(on_event, RulesEvent::NewCollectionFor(row.id.clone())));
    let spec = MenuSpec::new().section(MenuSection::new().entries(toggles)).section(MenuSection::new().entry(new)).scrollable();
    Submenu::new("rule.file", MenuText::key("data.menu.add_to_collection"), spec).icon(LucideIcon::FolderPlus)
}

/// Edit, quote and version history, filing, then delete.
pub(super) fn rule_menu(row: &RuleRow, collections: &[(CollectionId, String)], on_event: &RulesAction) -> MenuSpec {
    let edit = MenuItem::new("rule.edit", MenuText::key("rules.edit")).icon(LucideIcon::Pencil).on_click(send(on_event, RulesEvent::Edit(row.id.clone())));
    let quote = MenuItem::new("rule.quote", MenuText::key("rules.quote")).icon(LucideIcon::Quote).on_click(send(on_event, RulesEvent::Quote(row.id.clone())));
    let history = MenuItem::new("rule.history", MenuText::key("data.history.title")).icon(LucideIcon::RotateCcwClock).on_click(send(on_event, RulesEvent::History(row.id.clone())));
    let delete = MenuItem::new("rule.delete", MenuText::key("rules.delete")).icon(LucideIcon::Trash).destructive().on_click(send(on_event, RulesEvent::Delete(row.id.clone())));
    let keep = MenuSection::new().entry(file_submenu(row, collections, on_event));
    MenuSpec::new().section(MenuSection::new().entry(edit).entry(quote).entry(history)).section(keep).section(MenuSection::new().entry(delete))
}
