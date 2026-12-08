//! "…" ▸ Edit & history ▸ Text studio ▸ — one entry per tab, each opening the studio there.

use super::{tab_icon, StudioEvent, StudioTab};
use crate::ui::features::data::{DataControls, DataEvent};
use crate::ui::icons::LucideIcon;
use crate::ui::menus::{post_ids as ids, MenuItem, MenuSpec, MenuText, Submenu};

fn tab_item(controls: &DataControls, tab: StudioTab) -> MenuItem {
    let on_event = controls.on_event.clone();
    let event = DataEvent::TextStudio(StudioEvent::Open(controls.post_id.clone(), tab));
    MenuItem::new(format!("{}{}", ids::TEXT_STUDIO_PREFIX, tab.key()), MenuText::key(format!("studio.tab.{}", tab.key())))
        .icon(tab_icon(tab))
        .on_click(move |window, cx| on_event(event.clone(), window, cx))
}

/// The submenu, on any post whose text is not sealed.
pub fn studio_submenu(controls: &DataControls) -> Option<Submenu> {
    let spec = MenuSpec::of(StudioTab::ALL.map(|tab| tab_item(controls, tab)));
    (!controls.locked).then(|| Submenu::new(ids::TEXT_STUDIO, MenuText::key("studio.menu"), spec).icon(LucideIcon::Sliders))
}
