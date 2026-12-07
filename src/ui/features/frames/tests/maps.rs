//! The map-shaped boards: where each renderer puts the pieces, how links are drawn between
//! them (bent, cut at the cards, chipped halfway), the loop read-out and badge letter, the
//! link menu within the menu rules, and every word in every language.

use super::board::{BoardView, PieceView};
use super::map::{paths, place, MapView};
use super::map_chip::{chip_words, link_menu, relations};
use super::map_geometry::{chip_spot, control, edge_path, inside, Bend};
use super::map_loops::{expected, letter, verdict_key};
use crate::domain::canvas::LinkKind;
use crate::domain::frames::{grid_spot, main_loop, ring_spot, FrameSpec, LinkStyle, LoopKind, Place, ToolKey};
use crate::domain::PostId;
use crate::i18n::Language;
use crate::theme::ThemeTokens;
use crate::ui::features::data::DataAction;
use std::rc::Rc;

fn piece(id: &str) -> PieceView {
    PieceView { id: PostId::new(id), place: Place::Node, text: id.to_uppercase(), author: "Sam".into(), linked: false, output: None }
}

fn board<'a>(tool: ToolKey, names: &[&str], spec: &'a FrameSpec) -> BoardView<'a> {
    let on_event: DataAction = Rc::new(|_, _, _| {});
    let map = MapView { edges: spec.edges.clone(), ..MapView::default() };
    BoardView { frame: PostId::new("frame"), tool, question: "Q".into(), spec, pieces: names.iter().map(|name| piece(name)).collect(), selected: None, writing: None, mode: None, collapsed: Box::leak(Box::default()), can_ask: true, map, on_event }
}

fn has(key: &str) -> bool {
    Language::ALL.iter().all(|language| crate::_rust_i18n_try_translate(language.code(), key).is_some())
}

fn ids(names: &[&str]) -> Vec<PostId> {
    names.iter().map(|name| PostId::new(*name)).collect()
}

#[test]
fn links_bend_their_own_way_and_stop_at_the_cards() {
    let (a, b, centre) = ((100.0, 100.0), (300.0, 100.0), (200.0, 250.0));
    let straight = control(a, b, centre, Bend::Straight, false);
    assert_eq!(straight, (200.0, 100.0));
    assert!(control(a, b, centre, Bend::Chord, false).1 > 100.0, "a chord bends toward the centre");
    assert!(control(a, b, centre, Bend::Arc, false).1 < 100.0, "an arc bends away from it");
    let there = control(a, b, centre, Bend::Straight, true);
    let back = control(b, a, centre, Bend::Straight, true);
    assert!((there.1 - back.1).abs() > 1.0, "a two-way pair is pushed apart");
    let half = (40.0, 20.0);
    let path = edge_path(a, b, centre, Bend::Chord, false, half);
    assert!(path.len() > 2 && path.iter().all(|p| !inside(*p, a, half) && !inside(*p, b, half)));
    assert!(chip_spot(&path).is_some_and(|(x, _)| (x - 200.0).abs() < 5.0));
    assert!(edge_path(a, (110.0, 100.0), centre, Bend::Straight, false, half).len() < 2, "overlapping cards draw nothing");
    assert_eq!(chip_spot(&[]), None);
}

#[test]
fn each_renderer_places_its_pieces_inside_the_square() {
    let theme = ThemeTokens::default();
    let side = theme.frame_map_size.as_f32();
    assert!(side > 0.0);
    let mut spec = FrameSpec::new(ToolKey::ConceptMap, None);
    spec.connect(&PostId::new("a"), &PostId::new("b"), LinkStyle::Labelled);
    let view = board(ToolKey::ConceptMap, &["a", "b", "c"], &spec);
    let ring = place(&view, &theme, |index, count, _| ring_spot(index, count, super::circles::RING));
    let grid = place(&view, &theme, |index, count, _| grid_spot(index, count));
    for placed in ring.iter().chain(&grid) {
        assert!((0.0..=side).contains(&placed.at.0) && (0.0..=side).contains(&placed.at.1));
    }
    assert!((ring[0].at.0 - side / 2.0).abs() < 1e-3 && ring[0].at.1 < side / 2.0, "the first element at the top");
    let drawn = paths(&view, &ring, Bend::Chord, &theme);
    assert_eq!(drawn.len(), 1);
    assert_eq!(drawn[0].0.from.as_str(), "a");
}

#[test]
fn a_loop_runs_round_the_ring_in_its_own_order() {
    let mut spec = FrameSpec::new(ToolKey::BalancingLoop, None);
    let p = ids(&["a", "b", "c", "d"]);
    spec.connect(&p[2], &p[0], LinkStyle::Signed);
    spec.connect(&p[0], &p[3], LinkStyle::Signed);
    let closing = spec.connect(&p[3], &p[2], LinkStyle::Signed).unwrap();
    let view = board(ToolKey::BalancingLoop, &["a", "b", "c", "d"], &spec);
    assert_eq!(super::loop_map::ring_order(&view), ids(&["c", "a", "d", "b"]), "the loop first, as it runs, then the rest");
    let found = main_loop(&spec.edges);
    assert_eq!((letter(found.as_ref()), verdict_key(ToolKey::BalancingLoop, found.as_ref())), ("R", "frames.map.loop.not_balancing".to_string()));
    spec.flip_sign(closing);
    let found = main_loop(&spec.edges);
    assert_eq!((letter(found.as_ref()), verdict_key(ToolKey::BalancingLoop, found.as_ref())), ("B", "frames.map.loop.is_balancing".to_string()));
    assert_eq!(verdict_key(ToolKey::ReinforcingLoop, None), "frames.map.loop.none");
    assert_eq!(letter(None), "?");
    assert_eq!((expected(ToolKey::ReinforcingLoop), expected(ToolKey::ConnectionCircles)), (Some(LoopKind::Reinforcing), None));
}

#[test]
fn a_links_menu_offers_what_its_style_can_change_within_the_menu_rules() {
    let on_event: DataAction = Rc::new(|_, _, _| {});
    let mut spec = FrameSpec::new(ToolKey::ConceptMap, None);
    let p = ids(&["a", "b"]);
    let labelled = spec.connect(&p[0], &p[1], LinkStyle::Labelled).unwrap();
    let signed = spec.connect(&p[1], &p[0], LinkStyle::Signed).unwrap();
    for id in [labelled, signed] {
        let menu = link_menu(spec.edge(id).unwrap(), &on_event);
        assert!(crate::ui::menus::rules::violations(&menu).is_empty(), "{:?}", crate::ui::menus::rules::violations(&menu));
        assert!(crate::ui::menus::rules::label_keys(&menu).iter().all(|key| has(key)), "every label in every language");
    }
    let keys = |id| crate::ui::menus::rules::label_keys(&link_menu(spec.edge(id).unwrap(), &on_event));
    assert!(keys(signed).contains(&"frames.map.flip".to_string()) && !keys(signed).contains(&"frames.map.relation".to_string()));
    assert!(keys(labelled).contains(&"frames.map.relation".to_string()) && !keys(labelled).contains(&"frames.map.flip".to_string()));
    assert_eq!(relations().count(), LinkKind::ALL.len() - 1);
    assert_eq!(chip_words(spec.edge(signed).unwrap()), "+");
    spec.relabel(labelled, LinkKind::Custom, "feeds");
    assert_eq!(chip_words(spec.edge(labelled).unwrap()), "feeds");
}

#[test]
fn every_word_of_the_maps_is_in_every_language() {
    let words = [
        "link_from", "chip", "flip", "relation", "own_words", "own_words_hint", "remove", "save", "keep", "drop", "suggested", "already",
        "linking_signed", "linking_labelled", "hint_signed", "hint_labelled", "hint_concept", "loops", "no_loops",
    ];
    for word in words {
        assert!(has(&format!("frames.map.{word}")), "frames.map.{word}");
    }
    for kind in [LoopKind::Balancing, LoopKind::Reinforcing] {
        assert!(has(&format!("frames.map.loop.is_{}", kind.key())) && has(&format!("frames.map.loop.not_{}", kind.key())));
    }
    assert!(has("frames.map.loop.none") && has("frames.map.loop.unsigned"));
    let spec = FrameSpec::new(ToolKey::ConceptMap, None);
    let view = board(ToolKey::ConceptMap, &[], &spec);
    assert!(has(super::map_panel::hint_key(&view)));
}
