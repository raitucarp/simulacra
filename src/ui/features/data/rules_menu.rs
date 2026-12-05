//! "When…then…" in the post menu (if-then posts): a new rule that watches this post, and the
//! rules already watching it, each opening the editor.

use super::events::DataEvent;
use super::post_menu::{item, DataControls};
use crate::ui::icons::LucideIcon;
use crate::ui::menus::{post_ids as ids, MenuSection, MenuSpec, MenuText, Submenu};

/// The submenu, on the user's own posts and on any post a rule already watches.
pub(super) fn rules_submenu(controls: &DataControls) -> Option<Submenu> {
    let watched = &controls.facts.rules;
    if !controls.own && watched.is_empty() {
        return None;
    }
    let post = &controls.post_id;
    let new = item(ids::RULE_NEW, MenuText::key("rules.menu.new_for_post"), LucideIcon::Plus, DataEvent::Rule(post.clone(), None), &controls.on_event);
    let existing = watched.iter().map(|(rule, words)| {
        let label = MenuText::keyed("rules.menu.watching", words.clone());
        item(format!("{}{rule}", ids::RULE_EDIT_PREFIX), label, LucideIcon::Zap, DataEvent::Rule(post.clone(), Some(rule.clone())), &controls.on_event)
    });
    let mut spec = MenuSpec::new().section(MenuSection::new().entry(new));
    if !watched.is_empty() {
        spec = spec.section(MenuSection::labelled("rules.menu.watching").entries(existing));
    }
    Some(Submenu::new(ids::RULES, MenuText::key("rules.menu.when_then"), spec).icon(LucideIcon::Zap))
}
