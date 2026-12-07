use super::arrange::{fan_out, grid, radial, tidy};
use super::geometry::{snap, BoardRect, Side, COLLAPSED_HEIGHT, GRID};
use super::layout::{guides, settle};
use super::link::{Connection, Direction, LinkEnd, LinkKind, Routing};
use super::validate::MAX_LABEL_CHARS;
use super::*;
use crate::domain::post::{PostKind, Tint};
use crate::domain::PostId;

fn id(n: &str) -> PostId {
    PostId::new(n)
}

fn board(posts: &[&str]) -> CanvasSpec {
    let mut spec = CanvasSpec::default();
    for (i, post) in posts.iter().enumerate() {
        spec.place(CanvasItem::at(&id(post), i as i32 * 300, 0));
    }
    spec
}

#[test]
fn a_canvas_round_trips_through_its_post_kind() {
    let mut spec = board(&["a", "b", "c"]);
    spec.items[1].collapsed = true;
    spec.items[2].tint = Some(Tint::Mint);
    spec.items[2].sticky = true;
    spec.groups.push(CanvasGroup { id: 1, label: "Sources".into(), rect: BoardRect::new(0, 0, 600, 300), tint: Some(Tint::Sky), parent: None });
    spec.groups.push(CanvasGroup { id: 2, label: "Key".into(), rect: BoardRect::new(10, 10, 100, 100), tint: None, parent: Some(1) });
    let mut link = Connection::new(0, &id("a"), &id("b"), LinkKind::Custom);
    link.label = "inspired".into();
    link.direction = Direction::Both;
    link.routing = Routing::Elbow;
    link.from.side = Side::Right;
    link.why = Some(id("why"));
    spec.connect(link).unwrap();
    spec.template = Some(Template::ArgumentWeb);
    let kind = PostKind::Canvas(Box::new(spec.clone()));
    assert_eq!(kind.key(), "canvas");
    assert_eq!(PostKind::from_stored("canvas", &kind.payload_json()), kind);
    let json = serde_json::to_string(&kind).unwrap();
    assert_eq!(serde_json::from_str::<PostKind>(&json).unwrap(), kind);
    assert_eq!(kind.canvas(), Some(&spec));
}

#[test]
fn unreadable_or_old_canvases_still_open() {
    assert_eq!(PostKind::from_stored("canvas", "not json"), PostKind::Canvas(Box::default()));
    let old = r#"{"items":[{"post":"a","x":4,"y":8}],"links":[{"id":3,"from":{"post":"a"},"to":{"post":"gone"}}]}"#;
    let Some(spec) = PostKind::from_stored("canvas", old).canvas().cloned() else { panic!("not a canvas") };
    assert_eq!(spec.items[0].rect().w, geometry::CARD_WIDTH);
    assert!(spec.links.is_empty(), "a connection to a card that left is dropped");
}

#[test]
fn connections_are_validated() {
    let mut spec = board(&["a", "b", "c"]);
    let ab = Connection::new(0, &id("a"), &id("b"), LinkKind::Supports);
    assert_eq!(spec.check_link(&Connection::new(0, &id("a"), &id("a"), LinkKind::Supports)), Err(LinkProblem::SelfLoop));
    assert_eq!(spec.check_link(&Connection::new(0, &id("a"), &id("z"), LinkKind::Supports)), Err(LinkProblem::MissingEnd));
    assert_eq!(spec.check_link(&Connection::new(0, &id("a"), &id("b"), LinkKind::Custom)), Err(LinkProblem::Unnamed));
    let mut long = ab.clone();
    long.label = "x".repeat(MAX_LABEL_CHARS + 1);
    assert_eq!(spec.check_link(&long), Err(LinkProblem::LabelTooLong));
    let first = spec.connect(ab.clone()).unwrap();
    assert_eq!(spec.connect(ab.clone()), Err(LinkProblem::Duplicate));
    assert!(spec.connect(Connection::new(0, &id("b"), &id("a"), LinkKind::Supports)).is_ok(), "the other way is another claim");
    assert!(spec.connect(Connection::new(0, &id("a"), &id("b"), LinkKind::Causes)).is_ok(), "another type");
    let mut both = Connection::new(0, &id("c"), &id("b"), LinkKind::PartOf);
    both.direction = Direction::Both;
    spec.connect(both).unwrap();
    let mut back = Connection::new(0, &id("b"), &id("c"), LinkKind::PartOf);
    back.direction = Direction::None;
    assert_eq!(spec.connect(back), Err(LinkProblem::Duplicate), "undirected pairs match either way");
    let edited = spec.link(first).cloned().unwrap().retyped(LinkKind::Contradicts);
    assert_eq!(edited.style, LinkKind::Contradicts.default_style());
    assert!(spec.update_link(edited).is_ok(), "an edit is not a duplicate of itself");
}

#[test]
fn removing_a_card_takes_its_connections_and_ids_stay_unique() {
    let mut spec = board(&["a", "b", "c"]);
    let ab = spec.connect(Connection::new(0, &id("a"), &id("b"), LinkKind::LeadsTo)).unwrap();
    let bc = spec.connect(Connection::new(0, &id("b"), &id("c"), LinkKind::LeadsTo)).unwrap();
    assert_ne!(ab, bc);
    assert!(!spec.place(CanvasItem::at(&id("a"), 5, 5)), "placing again only moves");
    assert_eq!(spec.items.len(), 3);
    assert!(spec.remove(&id("b")));
    assert!(spec.links.is_empty());
    assert_eq!(spec.neighbours(&id("a")), Vec::<PostId>::new());
}

#[test]
fn groups_nest_without_loops() {
    let mut spec = CanvasSpec::default();
    for (id, parent) in [(1, None), (2, Some(1)), (3, Some(2))] {
        spec.groups.push(CanvasGroup { id, label: id.to_string(), rect: BoardRect::default(), tint: None, parent });
    }
    assert_eq!(spec.group_depth(3), 2);
    assert!(spec.would_loop(1, 3));
    spec.groups[0].parent = Some(3);
    let spec = spec.tidied();
    assert_eq!(spec.group(1).unwrap().parent, None, "a loop is broken");
    let mut spec = spec;
    spec.remove_group(2);
    assert_eq!(spec.group(3).unwrap().parent, Some(1), "children move up");
}

#[test]
fn snapping_and_alignment_guides() {
    assert_eq!((snap(29, GRID), snap(31, GRID), snap(-11, GRID), snap(7, 1)), (20, 40, -20, 7));
    let other = BoardRect::new(100, 100, 200, 100);
    let moving = BoardRect::new(104, 400, 200, 100);
    let found = guides(&moving, &[other], 8);
    assert_eq!((found.dx, found.vertical, found.horizontal), (-4, Some(100), None));
    let ((x, y), _) = settle(&moving, &[other], 8, GRID);
    assert_eq!((x, y), (100, 400), "lined up on x, on the grid on y");
    let ((x, _), none) = settle(&BoardRect::new(133, 400, 10, 10), &[], 8, GRID);
    assert_eq!((x, none.vertical), (140, None));
}

#[test]
fn arranging_in_a_grid_tidy_and_radial() {
    let cards: Vec<(PostId, BoardRect)> = ["a", "b", "c", "d", "e"].iter().enumerate().map(|(i, n)| (id(n), BoardRect::new(i as i32 * 7, 0, 200, 100))).collect();
    let placed = grid(&cards);
    assert_eq!(placed.len(), 5);
    assert_eq!(placed[0].1, (0, 0));
    assert_eq!((placed[2].1, placed[3].1), ((480, 0), (0, 140)), "three columns for five cards");
    let tidied = tidy(&cards);
    let rects: Vec<BoardRect> = tidied.iter().map(|(_, (x, y))| BoardRect::new(*x, *y, 200, 100)).collect();
    for (i, a) in rects.iter().enumerate() {
        assert!(rects[i + 1..].iter().all(|b| !a.overlaps(b)), "tidy leaves no overlaps");
        assert_eq!((a.x % GRID, a.y % GRID), (0, 0));
    }
    let hub = BoardRect::new(0, 0, 200, 100);
    let ring = radial(&hub, &cards[..4]);
    let (cx, cy) = hub.center();
    let top = ring[0].1;
    assert!(top.1 + 50 < cy && (top.0 + 100 - cx).abs() <= 1, "the first spoke sits on top");
    let rings: Vec<BoardRect> = ring.iter().map(|(_, (x, y))| BoardRect::new(*x, *y, 200, 100)).collect();
    assert!(rings.iter().all(|r| !r.overlaps(&hub)));
}

#[test]
fn expanding_fans_out_beside_the_card_and_around_others() {
    let origin = BoardRect::new(0, 0, 240, 160);
    let blocker = BoardRect::new(320, -400, 240, 900);
    let spots = fan_out(&origin, 3, 240, &[origin, blocker]);
    assert_eq!(spots.len(), 3);
    for (x, y) in &spots {
        let rect = BoardRect::new(*x, *y, 240, 160);
        assert!(*x > origin.right() && !rect.overlaps(&blocker) && !rect.overlaps(&origin));
    }
}

#[test]
fn level_of_detail_thresholds() {
    assert_eq!(Detail::at(0.2, false), Detail::Block);
    assert_eq!(Detail::at(lod::BLOCK_BELOW, false), Detail::Title);
    assert_eq!(Detail::at(0.9, false), Detail::Summary);
    assert_eq!(Detail::at(lod::SUMMARY_BELOW, false), Detail::Full);
    assert_eq!(Detail::at(3.0, true), Detail::Title, "collapsed cards stay a title");
    assert_eq!(Detail::at(0.1, true), Detail::Block);
    assert!(Detail::Summary.shows_byline() && !Detail::Title.shows_byline());
    assert_eq!((Detail::Summary.body_lines(), Detail::Full.body_lines()), (Some(3), None));
    let mut item = CanvasItem::at(&id("a"), 0, 0);
    item.collapsed = true;
    assert_eq!(item.rect().h, COLLAPSED_HEIGHT);
}

#[test]
fn starter_boards_are_consistent() {
    for template in Template::ALL {
        let groups = template.groups();
        assert!(groups.iter().all(|g| g.parent.is_none_or(|p| p < groups.len() && groups[p].rect.encloses(&g.rect))), "{template:?}");
        let notes = template.notes();
        assert!(!notes.is_empty());
        assert!(template.links().iter().all(|(a, b, _)| a != b && *a < notes.len() && *b < notes.len()));
        assert!(template.text_key("question").starts_with("canvas.template."));
    }
}

#[test]
fn property_links_are_drawn_between_cards_on_the_canvas() {
    let mut spec = board(&["a", "b"]);
    let property = |to: &str, label: &str| PropertyLink { from: id("a"), to: id(to), label: label.into() };
    let drawn = derived_links(&spec, &[property("b", "author"), property("z", "author"), property("a", "self")]);
    assert_eq!(drawn.len(), 1);
    assert!(derived::is_derived(drawn[0].id) && drawn[0].label == "author");
    let mut manual = Connection::new(0, &id("a"), &id("b"), LinkKind::Custom);
    manual.label = "author".into();
    spec.connect(manual).unwrap();
    assert!(derived_links(&spec, &[property("b", "author")]).is_empty(), "a hand-drawn twin wins");
    assert_eq!(LinkEnd::of(&id("a")).side, Side::Auto);
}

#[test]
fn a_pasted_link_names_its_post() {
    assert_eq!(paste::linked_post(" simulacra://net/post/post_42 "), Some(id("post_42")));
    assert_eq!(paste::linked_post("simulacra://net/post/post_42)"), Some(id("post_42")));
    assert_eq!(paste::linked_post("post_abc"), Some(id("post_abc")));
    assert_eq!(paste::linked_post("hello"), None);
    assert_eq!(paste::linked_post("simulacra://net/profile/x"), None);
}
