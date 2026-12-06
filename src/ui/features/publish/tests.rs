//! The Publications place's menus keep the menu rules (short, nested, every entry with an
//! icon), and every format, template and role has its words and picture.

use super::menus::{pin_menu, role_menu};
use super::{publish_menu, ChainRow, PublishAction, ReleaseRow, RowKind};
use crate::domain::data::history::SemVer;
use crate::domain::publish::{EntryRole, FormatKey, TargetKind, TemplateKey};
use crate::ui::illustration::{FormatArt, PublishArt};
use crate::ui::menus::rules::violations;
use std::rc::Rc;

fn quiet() -> PublishAction {
    Rc::new(|_, _, _| {})
}

fn row() -> ChainRow {
    ChainRow { index: 0, depth: 0, role: EntryRole::Chapter, kind: RowKind::Post, title: "A walk".into(), number: Some("1".into()), pinned: Some(SemVer::new(1, 1, 0)), versions: vec![SemVer::ORIGINAL, SemVer::new(1, 1, 0)], missing: false }
}

#[test]
fn the_publish_menu_keeps_the_menu_rules() {
    let releases = vec![ReleaseRow { index: 0, version: SemVer::ORIGINAL, when: "today".into(), format: FormatKey::Epub, target: TargetKind::Folder, place: "out.epub".into() }];
    for spec in [publish_menu(&quiet(), &[]), publish_menu(&quiet(), &releases), role_menu(&row(), &quiet()), pin_menu(&row(), &quiet())] {
        assert_eq!(violations(&spec), Vec::<String>::new());
    }
}

#[test]
fn every_format_template_and_role_has_words_and_a_picture() {
    let missing = |key: String| rust_i18n::t!(key.as_str()).to_string() == key;
    for format in FormatKey::ALL {
        assert!(!missing(format!("publish.format.{}", format.key())), "{format:?}");
        assert_eq!(FormatArt::of(*format).key(), format.key());
    }
    for template in TemplateKey::ALL {
        assert!(!missing(format!("publish.template.{}.name", template.key())), "{template:?}");
        assert!(!missing(format!("publish.template.{}.about", template.key())), "{template:?}");
        assert_eq!(PublishArt::of_template(*template).key(), template.key());
    }
    for role in EntryRole::ALL {
        assert!(!missing(format!("publish.role.{}", role.key())), "{role:?}");
    }
}
