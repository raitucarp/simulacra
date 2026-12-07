//! "…" ▸ Organize ▸ Properties: Add property…, then the keys used most recently (each opens the
//! picker at the post step with that key), then Manage…. On any post but a locked one: on
//! someone else's post the user's properties are kept as annotations.

use super::keys::{key_icon, key_label};
use super::PropertyEvent;
use crate::ui::features::data::{DataAction, DataControls, DataEvent};
use crate::ui::icons::LucideIcon;
use crate::ui::menus::{post_ids as ids, MenuItem, MenuSection, MenuSpec, MenuText, Submenu};

fn item(id: impl Into<gpui_kit::SharedString>, label: MenuText, icon: LucideIcon, event: PropertyEvent, on_event: &DataAction) -> MenuItem {
    let on_event = on_event.clone();
    MenuItem::new(id, label).icon(icon).on_click(move |window, cx| on_event(DataEvent::Property(event.clone()), window, cx))
}

/// The menu id of a recent key (`post.property.key.inspired_by`).
pub fn key_item_id(key: &str) -> String {
    format!("{}{}", ids::PROPERTY_KEY_PREFIX, key.replace(' ', "_"))
}

/// The submenu of the post `controls` describe; `None` on a locked post.
pub fn properties_submenu(controls: &DataControls) -> Option<Submenu> {
    if controls.locked {
        return None;
    }
    let (post, on_event) = (&controls.post_id, &controls.on_event);
    let add = item(ids::PROPERTY_ADD, MenuText::key("properties.menu.add"), LucideIcon::Plus, PropertyEvent::Add(post.clone(), None), on_event);
    let recent = controls.ideas.properties.recent_keys.iter().map(|key| {
        let label = MenuText::plain(key_label(key));
        item(key_item_id(key), label, key_icon(key), PropertyEvent::Add(post.clone(), Some(key.clone())), on_event)
    });
    let manage = item(ids::PROPERTY_MANAGE, MenuText::key("properties.menu.manage"), LucideIcon::Sliders, PropertyEvent::Manage(post.clone()), on_event);
    let mut spec = MenuSpec::new().section(MenuSection::new().entry(add));
    if !controls.ideas.properties.recent_keys.is_empty() {
        spec = spec.section(MenuSection::labelled("properties.menu.recent_keys").entries(recent));
    }
    let spec = spec.section(MenuSection::new().entry(manage));
    Some(Submenu::new(ids::PROPERTIES, MenuText::key("properties.menu.title"), spec).icon(LucideIcon::Waypoints))
}
