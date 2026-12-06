//! The studio's wiring: every operator and family has an icon and a picture, the menus keep the
//! structure rules, and the tabs have stable, distinct keys.

use super::icons::ICON_KEYS;
use super::{family_art, tab_art, StudioTab};
use super::add_menu::add_menu;
use crate::domain::text_ops::{registry, Family};
use crate::ui::features::data::DataAction;
use crate::ui::illustration::{ILLUSTRATION_EXT, ILLUSTRATION_ROOT};
use std::collections::HashSet;
use std::rc::Rc;

fn mapped(key: &str) -> bool {
    ICON_KEYS.iter().any(|(name, _)| *name == key)
}

#[test]
fn every_operator_and_family_icon_key_has_an_icon() {
    for op in registry() {
        assert!(mapped(op.icon()), "{} uses icon key {}", op.key(), op.icon());
    }
    for family in Family::ALL {
        assert!(mapped(family.icon()), "family {} icon {}", family.key(), family.icon());
    }
}

#[test]
fn every_operator_art_key_is_its_family_picture() {
    for op in registry() {
        let path = family_art(op.family()).path();
        assert_eq!(path, format!("{ILLUSTRATION_ROOT}/{}.{ILLUSTRATION_EXT}", op.art()), "{}", op.key());
    }
}

#[test]
fn every_tab_but_modifiers_has_a_picture_and_keys_are_distinct() {
    let keys: HashSet<&str> = StudioTab::ALL.iter().map(|tab| tab.key()).collect();
    assert_eq!(keys.len(), StudioTab::ALL.len());
    for tab in StudioTab::ALL {
        assert_eq!(tab_art(tab).is_some(), tab != StudioTab::Modifiers, "{}", tab.key());
    }
}

#[test]
fn the_add_menu_keeps_the_menu_rules() {
    let on_event: DataAction = Rc::new(|_, _, _| {});
    let spec = add_menu(&on_event);
    assert_eq!(crate::ui::menus::rules::violations(&spec), Vec::<String>::new());
    assert_eq!(spec.entries().count(), Family::ALL.len());
}

/// Keys built at run time (`studio.op.<key>.name` …) that the English strings must hold.
fn dynamic_keys() -> Vec<String> {
    use crate::domain::text_ops::lens::{lighting::Lighting, overlays::Overlay, world::WorldKind};
    use crate::domain::text_ops::ParamKind;
    let mut keys: Vec<String> = Family::ALL.iter().map(|f| format!("studio.family.{}", f.key())).collect();
    keys.extend(StudioTab::ALL.iter().map(|t| format!("studio.tab.{}", t.key())));
    keys.extend(Lighting::ALL.iter().flat_map(|l| [format!("studio.lighting.{}", l.key()), format!("studio.lighting.{}.about", l.key())]));
    keys.extend(Overlay::ALL.iter().flat_map(|o| [format!("studio.overlay.{}", o.key()), format!("studio.overlay.{}.about", o.key())]));
    keys.extend(WorldKind::ALL.iter().map(|k| format!("studio.world.{}", k.key())));
    for op in registry() {
        keys.extend([format!("studio.op.{}.name", op.key()), format!("studio.op.{}.hint", op.key())]);
        for spec in op.params() {
            keys.push(format!("studio.param.{}", spec.key));
            if let ParamKind::Choice { options, .. } = spec.kind {
                keys.extend(options.iter().map(|option| format!("studio.choice.{option}")));
            }
        }
    }
    keys
}

#[test]
fn every_dynamic_key_has_english_text() {
    let missing: Vec<String> = dynamic_keys().into_iter().filter(|key| rust_i18n::t!(key.as_str(), locale = "en") == key.as_str()).collect();
    assert!(missing.is_empty(), "missing strings: {missing:?}");
}
