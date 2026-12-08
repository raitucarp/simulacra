//! "When…then…" in the post menu (if-then posts): a new rule that watches this post, the
//! rules already watching it, each opening the editor, and pausing them all at once (or
//! turning them all back on when every one is paused).

use super::events::DataEvent;
use super::post_menu::{item, DataControls};
use crate::ui::icons::LucideIcon;
use crate::ui::menus::{post_ids as ids, MenuItem, MenuSection, MenuSpec, MenuText, Submenu};

/// "Pause all on this post" while any rule on it runs, else "Resume all on this post".
fn pause_all(controls: &DataControls) -> MenuItem {
    let post = controls.post_id.clone();
    if controls.facts.rules.iter().any(|rule| rule.enabled) {
        item(ids::RULE_PAUSE_ALL, MenuText::key("rules.menu.pause_all"), LucideIcon::Pause, DataEvent::RulesOn(post, false), &controls.on_event)
    } else {
        item(ids::RULE_RESUME_ALL, MenuText::key("rules.menu.resume_all"), LucideIcon::Play, DataEvent::RulesOn(post, true), &controls.on_event)
    }
}

/// The submenu, on the user's own posts and on any post a rule already watches.
pub(super) fn rules_submenu(controls: &DataControls) -> Option<Submenu> {
    let watched = &controls.facts.rules;
    if !controls.own && watched.is_empty() {
        return None;
    }
    let post = &controls.post_id;
    let new = item(ids::RULE_NEW, MenuText::key("rules.menu.new_for_post"), LucideIcon::Plus, DataEvent::Rule(post.clone(), None), &controls.on_event);
    let existing = watched.iter().map(|rule| {
        let label = MenuText::keyed("rules.menu.watching", rule.words.clone());
        item(format!("{}{}", ids::RULE_EDIT_PREFIX, rule.id), label, LucideIcon::Zap, DataEvent::Rule(post.clone(), Some(rule.id.clone())), &controls.on_event)
    });
    let mut spec = MenuSpec::new().section(MenuSection::new().entry(new));
    if !watched.is_empty() {
        spec = spec.section(MenuSection::labelled("rules.menu.watching").entries(existing)).section(MenuSection::new().entry(pause_all(controls)));
    }
    Some(Submenu::new(ids::RULES, MenuText::key("rules.menu.when_then"), spec).icon(LucideIcon::Zap))
}
