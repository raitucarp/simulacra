//! "Place on canvas ▸" in the post menu (research canvases): the newest canvases, then a new
//! canvas holding the post.

use super::events::DataEvent;
use super::post_menu::{item, DataControls};
use crate::ui::icons::LucideIcon;
use crate::ui::menus::{post_ids as ids, MenuSection, MenuSpec, MenuText, Submenu};

/// Canvases listed in the submenu.
pub const RECENT_CANVASES: usize = 6;

/// The submenu, on every post but a canvas.
pub(super) fn canvas_submenu(controls: &DataControls) -> Option<Submenu> {
    if controls.ideas.canvases.iter().any(|(canvas, _)| canvas == &controls.post_id) {
        return None;
    }
    let post = &controls.post_id;
    let recent = controls.ideas.canvases.iter().take(RECENT_CANVASES).map(|(canvas, name)| {
        item(format!("{}{canvas}", ids::CANVAS_PLACE_PREFIX), MenuText::plain(name.clone()), LucideIcon::Map, DataEvent::PlaceOnCanvas(post.clone(), Some(canvas.clone())), &controls.on_event)
    });
    let new = item(ids::CANVAS_NEW, MenuText::key("canvas.menu.place_new"), LucideIcon::Plus, DataEvent::PlaceOnCanvas(post.clone(), None), &controls.on_event);
    let mut spec = MenuSpec::new();
    if !controls.ideas.canvases.is_empty() {
        spec = spec.section(MenuSection::labelled("canvas.menu.recent").entries(recent));
    }
    Some(Submenu::new(ids::CANVAS, MenuText::key("canvas.menu.place"), spec.section(MenuSection::new().entry(new))).icon(LucideIcon::Map))
}
