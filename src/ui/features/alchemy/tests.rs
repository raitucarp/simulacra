//! The bench's menus keep the menu rules, every node has its shelf, icon and words, every
//! family and recipe its picture, and the geometry finds what lies under the pointer.

use super::add_menu::{add_spec, matches, Addable};
use super::geometry::{boxed, hit, socket_at, Hit, Sizes};
use super::labels::node_name;
use crate::domain::alchemy::{recipe, AlchemySpec, Family, NodeKind, Pin, RecipeKey};
use crate::i18n::Language;
use crate::ui::illustration::AlchemyArt;
use crate::ui::menus::rules::violations;
use std::path::Path;
use std::rc::Rc;

const SIZES: Sizes = Sizes { width: 200.0, header: 20.0, row: 20.0, socket: 10.0, preview: 40.0 };

fn has(key: &str) -> bool {
    Language::ALL.iter().all(|language| crate::_rust_i18n_try_translate(language.code(), key).is_some())
}

#[test]
fn the_add_menu_keeps_to_the_menu_rules() {
    let spec = add_spec(Rc::new(|_, _, _| {}));
    assert_eq!(violations(&spec), Vec::<String>::new());
}

#[test]
fn every_node_sits_on_its_shelf_with_words_in_every_language() {
    for kind in NodeKind::ALL {
        let (family, shelf) = kind.place();
        assert!(family.shelves().contains(&shelf), "{kind:?} shelf");
        assert!(NodeKind::on_shelf(family, shelf).any(|k| k == *kind), "{kind:?} listed");
        assert!(has(&format!("alchemy.node.{}.name", kind.key())) && has(&format!("alchemy.node.{}.hint", kind.key())), "{kind:?} words");
        for def in kind.params() {
            assert!(has(&format!("alchemy.param.{}", def.key)), "{kind:?} {}", def.key);
        }
        for port in kind.inputs().iter().chain(kind.outputs()) {
            assert!(has(&format!("alchemy.port.{}", port.key)), "{kind:?} port {}", port.key);
        }
    }
}

#[test]
fn every_family_and_recipe_has_its_picture_and_words() {
    for family in Family::ALL {
        let art = AlchemyArt::of_family(family.key()).expect("a family card");
        assert!(Path::new("assets").join(art.path()).is_file(), "{family:?}");
        assert!(has(&format!("alchemy.family.{}", family.key())));
        assert!(family.shelves().iter().all(|shelf| has(&format!("alchemy.shelf.{}", shelf.key()))));
    }
    for key in RecipeKey::ALL {
        let art = AlchemyArt::of_recipe(key.key()).expect("a recipe card");
        assert!(Path::new("assets").join(art.path()).is_file(), "{key:?}");
        assert!(has(&format!("alchemy.recipe.{}.name", key.key())) && has(&format!("alchemy.recipe.{}.blurb", key.key())));
    }
}

#[test]
fn the_search_lists_nodes_by_name() {
    assert!(matches("  ").is_empty());
    let name = node_name(NodeKind::Words);
    assert!(matches(&name.to_uppercase()).contains(&Addable::Kind(NodeKind::Words)));
}

#[test]
fn the_pointer_finds_sockets_nodes_and_empty_bench() {
    let mut spec = AlchemySpec::default();
    let a = spec.add(NodeKind::ConstText, (0, 0));
    let b = spec.add(NodeKind::Words, (400, 0));
    let out = socket_at(spec.node(a).unwrap(), 0, true, &SIZES);
    assert_eq!(hit(&spec, out, &SIZES), Hit::Socket { pin: Pin::new(a, 0), output: true });
    let input = socket_at(spec.node(b).unwrap(), 0, false, &SIZES);
    assert_eq!(hit(&spec, input, &SIZES), Hit::Socket { pin: Pin::new(b, 0), output: false });
    assert_eq!(hit(&spec, (100.0, 30.0), &SIZES), Hit::Node(a));
    assert_eq!(hit(&spec, (300.0, 500.0), &SIZES), Hit::Empty);
    assert_eq!(boxed(&spec, (-10.0, -10.0), (50.0, 50.0), &SIZES), vec![a]);
    assert_eq!(boxed(&spec, (150.0, 10.0), (450.0, 20.0), &SIZES), vec![a, b]);
}

#[test]
fn every_recipe_lays_out_a_graph_that_runs() {
    for key in RecipeKey::ALL {
        let spec = recipe(*key, None);
        assert!(!spec.nodes.is_empty() && !spec.links.is_empty(), "{key:?}");
        assert!(crate::domain::alchemy::graph::topological(&spec).is_ok(), "{key:?}");
    }
}
