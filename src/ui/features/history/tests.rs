use super::*;
use crate::domain::PostId;
use crate::state::NavigationTab;
use gpui_kit::{point, px, ListOffset, ScrollHandle};

fn place(tab: NavigationTab, focus: Focus) -> Place {
    Place { tab, workspace: "write".into(), focus }
}

fn thread(id: &str) -> Focus {
    Focus::Thread(PostId::from(id.to_string()))
}

fn visit(history: &mut PlaceHistory, place: Place) {
    history.observe(place, Details::default(), Arrival::Visit);
}

#[test]
fn back_and_forward_walk_the_places_visited() {
    let mut history = PlaceHistory::default();
    assert!(!history.can_go_back() && !history.can_go_forward());
    visit(&mut history, place(NavigationTab::Timeline, Focus::None));
    visit(&mut history, place(NavigationTab::Knowledge, Focus::None));
    visit(&mut history, place(NavigationTab::Timeline, thread("a")));
    assert_eq!(history.back().map(|v| v.place.tab), Some(NavigationTab::Knowledge));
    assert_eq!(history.back().map(|v| v.place.tab), Some(NavigationTab::Timeline));
    assert!(history.back().is_none(), "nothing before the first place");
    assert_eq!(history.forward().map(|v| v.place.tab), Some(NavigationTab::Knowledge));
    visit(&mut history, place(NavigationTab::Search, Focus::None));
    assert!(!history.can_go_forward(), "a new visit forgets what was ahead");
    assert_eq!(history.len(), 3);
}

#[test]
fn staying_on_a_place_keeps_one_visit_with_fresh_details() {
    let mut history = PlaceHistory::default();
    let here = place(NavigationTab::Timeline, Focus::None);
    visit(&mut history, here.clone());
    let scrolled = Details { stream: Some(ListOffset { item_ix: 7, offset_in_item: px(12.0) }), docs_page: None };
    history.observe(here, scrolled.clone(), Arrival::Visit);
    assert_eq!(history.len(), 1);
    assert_eq!(history.current().map(|v| v.details.clone()), Some(scrolled));
}

#[test]
fn closing_a_thread_or_stepping_through_posts_is_not_a_visit() {
    let mut history = PlaceHistory::default();
    visit(&mut history, place(NavigationTab::Timeline, thread("a")));
    history.observe(place(NavigationTab::Timeline, thread("b")), Details::default(), Arrival::Quiet);
    assert_eq!(history.len(), 1, "J and K move without adding places");
    assert_eq!(history.current().map(|v| v.place.focus.clone()), Some(thread("b")));
    visit(&mut history, place(NavigationTab::Timeline, Focus::None));
    assert_eq!(history.len(), 1, "a closed thread is the same place");
}

#[test]
fn the_history_keeps_at_most_fifty_places() {
    let mut history = PlaceHistory::default();
    for n in 0..(MAX_VISITS + 10) {
        visit(&mut history, place(NavigationTab::Timeline, thread(&n.to_string())));
    }
    assert_eq!(history.len(), MAX_VISITS);
    let first = (0..MAX_VISITS).filter_map(|_| history.back()).last();
    assert_eq!(first.map(|v| v.place.focus), Some(thread("10")), "the oldest went first");
}

#[test]
fn results_are_offered_only_on_a_post_opened_from_search() {
    let mut history = PlaceHistory::default();
    visit(&mut history, place(NavigationTab::Search, Focus::None));
    history.observe(place(NavigationTab::Timeline, thread("hit")), Details::default(), Arrival::FromSearch);
    assert!(history.came_from_search());
    visit(&mut history, place(NavigationTab::Timeline, thread("next")));
    assert!(!history.came_from_search(), "another post is not the result");
    history.clear();
    assert!(history.is_empty() && !history.came_from_search());
}

#[test]
fn each_thread_opens_where_it_was_read_to() {
    let (mut threads, scroll) = (ThreadScroll::default(), ScrollHandle::new());
    let (a, b) = (PostId::from("a".to_string()), PostId::from("b".to_string()));
    threads.sync(Some(&a), &scroll);
    scroll.set_offset(point(px(0.0), px(-300.0)));
    threads.sync(Some(&a), &scroll);
    threads.sync(Some(&b), &scroll);
    assert_eq!(scroll.offset(), point(px(0.0), px(0.0)), "a new thread starts at its top");
    threads.sync(Some(&a), &scroll);
    assert_eq!(scroll.offset(), point(px(0.0), px(-300.0)), "an old one where it was left");
}
