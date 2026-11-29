//! How tall a menu is, to tell whether it fits without scrolling.

use super::entry::MenuEntry;
use super::spec::MenuSpec;
use crate::theme::menu::{MENU_HEADING, MENU_MAX_HEIGHT, MENU_MAX_SHARE, MENU_PADDING, MENU_ROW, MENU_SEPARATOR, MENU_TALL_ROW};
use gpui_kit::{rems, Rems, Window};

impl MenuSpec {
    /// Whether every row shows without scrolling.
    pub(super) fn fits(&self, window: &Window) -> bool {
        let height = rems(self.height()).to_pixels(window.rem_size());
        height <= (window.viewport_size().height * MENU_MAX_SHARE).min(MENU_MAX_HEIGHT.to_pixels(window.rem_size()))
    }

    /// The menu's height in rems.
    fn height(&self) -> f32 {
        let rows: f32 = self.entries().map(|entry| entry_height(entry).0).sum();
        let shown = self.sections.iter().filter(|section| !section.is_empty());
        let headings = shown.clone().filter(|section| section.label.is_some()).count() as f32 * MENU_HEADING.0;
        rows + headings + shown.count().saturating_sub(1) as f32 * MENU_SEPARATOR.0 + MENU_PADDING.0
    }
}

fn entry_height(entry: &MenuEntry) -> Rems {
    match entry {
        MenuEntry::Item(item) if item.detail.is_some() || item.disabled.is_some() => MENU_TALL_ROW,
        _ => MENU_ROW,
    }
}

#[cfg(test)]
mod tests {
    use crate::ui::menus::{MenuItem, MenuSection, MenuSpec, MenuText};

    fn items(count: usize) -> Vec<MenuItem> {
        (0..count).map(|n| MenuItem::new(format!("item.{n}"), MenuText::plain(format!("Item {n}")))).collect()
    }

    #[test]
    fn height_counts_rows_headings_and_separators() {
        let one = MenuSpec::of(items(1)).height();
        let two = MenuSpec::of(items(2)).height();
        assert!(two > one);
        let labelled = MenuSpec::new().section(MenuSection::labelled("language.select").entries(items(2))).height();
        assert!(labelled > two, "a heading takes a row");
        let apart = MenuSpec::new().section(MenuSection::new().entries(items(1))).section(MenuSection::new().entries(items(1))).height();
        assert!(apart > two, "a separator takes space");
        let detailed = MenuSpec::of([MenuItem::new("a", MenuText::plain("A".to_string())).detail(MenuText::plain("more".to_string()))]).height();
        assert!(detailed > one, "a second line takes space");
    }
}
