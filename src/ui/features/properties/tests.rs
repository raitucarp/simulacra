use super::keys::{key_icon, key_label, version_badge};
use super::menu::{key_item_id, properties_submenu};
use super::PropertySource;
use crate::domain::data::history::SemVer;
use crate::domain::post::properties::STARTER_KEYS;
use crate::domain::PostId;
use crate::i18n::Language;
use crate::ui::features::data::{DataControls, DataSource, IdeaSource};
use crate::ui::icons::LucideIcon;
use crate::ui::menus::{post_ids as ids, rules, MenuSection, MenuSpec};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

fn controls(own: bool, recent: &[&str], locked: bool) -> DataControls {
    let properties = PropertySource { recent_keys: recent.iter().map(|key| key.to_string()).collect(), open_backlinks: Vec::new() };
    let ideas = IdeaSource { properties, ..IdeaSource::default() };
    let source = DataSource { revisions: Rc::new(HashMap::new()), bookmarks: Rc::new(HashSet::new()), collections: Rc::new(Vec::new()), memberships: Rc::new(HashMap::new()), history_open: false, depth: Default::default(), ideas: Rc::new(ideas), versions: Default::default(), on_event: Rc::new(|_, _, _| {}) };
    DataControls { locked, ..source.controls(&PostId::new("p1"), own) }
}

#[test]
fn starter_keys_have_their_icons_and_are_translated_everywhere() {
    assert_eq!(key_icon("source"), LucideIcon::BookOpen);
    assert_eq!(key_icon("inspired by"), LucideIcon::Lightbulb);
    assert_eq!(key_icon("a key of my own"), LucideIcon::Tag, "a free key gets the tag");
    assert_eq!(key_label("a key of my own"), "a key of my own", "a free key shows as typed");
    let slugs = STARTER_KEYS.map(|key| crate::domain::post::properties::starter_key(key).expect("a starter").slug);
    for language in Language::ALL {
        for slug in slugs {
            assert!(crate::_rust_i18n_try_translate(language.code(), &format!("properties.key.{slug}")).is_some(), "{slug} in {}", language.code());
        }
    }
    assert_eq!(version_badge(SemVer::new(1, 2, 0)), "v1.2.0");
}

#[test]
fn the_submenu_offers_add_recent_keys_and_manage() {
    let submenu = properties_submenu(&controls(false, &["source", "my own key"], false)).expect("on someone else's post too, as annotations");
    let spec = MenuSpec::new().section(MenuSection::new().entry(submenu));
    for id in [ids::PROPERTY_ADD, ids::PROPERTY_MANAGE, &key_item_id("source"), "post.property.key.my_own_key"] {
        assert!(spec.reaches(id), "{id}");
    }
    assert_eq!(spec.path_of(ids::PROPERTY_ADD).map(|path| path.len()), Some(2), "Properties › Add property…");
    assert!(rules::violations(&spec).is_empty(), "{:#?}", rules::violations(&spec));
    let plain = properties_submenu(&controls(true, &[], false)).expect("own post");
    assert_eq!(plain.spec.entries().count(), 2, "without recent keys only Add and Manage");
    assert!(properties_submenu(&controls(true, &["source"], true)).is_none(), "nothing on a locked post");
}
