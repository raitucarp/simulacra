use super::{EmptyCause, StreamFilter};
use crate::state::FeedTab;
use jiff::civil::Date;

fn day() -> Date {
    jiff::civil::date(2026, 11, 27)
}

#[test]
fn a_lone_hashtag_is_a_tag_filter_and_other_text_is_words() {
    assert_eq!(StreamFilter::of("  #Mind "), Some(StreamFilter::Tag("#Mind".into())));
    assert_eq!(StreamFilter::of("#Mind body"), Some(StreamFilter::Words("#Mind body".into())));
    assert_eq!(StreamFilter::of("optics"), Some(StreamFilter::Words("optics".into())));
    assert_eq!(StreamFilter::of("#"), Some(StreamFilter::Words("#".into())));
    assert_eq!(StreamFilter::of("   "), None);
}

#[test]
fn the_narrowest_filter_names_the_empty_cause() {
    let tag = StreamFilter::Tag("#Mind".into());
    assert_eq!(EmptyCause::of("#Mind", Some(day()), FeedTab::Inbox, true), EmptyCause::Filter(tag));
    assert_eq!(EmptyCause::of("", Some(day()), FeedTab::Inbox, true), EmptyCause::Day(day()));
    assert_eq!(EmptyCause::of("", None, FeedTab::Inbox, true), EmptyCause::Tab(FeedTab::Inbox));
    assert_eq!(EmptyCause::of(" ", None, FeedTab::ForYou, false), EmptyCause::Network);
    assert_eq!(EmptyCause::of("", None, FeedTab::ForYou, true), EmptyCause::Hidden, "posts that live outside the stream");
}

#[test]
fn only_an_empty_network_says_the_network_is_empty() {
    let network = EmptyCause::Network.text().0;
    let causes = [
        EmptyCause::Filter(StreamFilter::Tag("#Mind".into())),
        EmptyCause::Filter(StreamFilter::Words("optics".into())),
        EmptyCause::Day(day()),
        EmptyCause::Tab(FeedTab::Dialectic),
        EmptyCause::Tab(FeedTab::Inbox),
        EmptyCause::Tab(FeedTab::Feelings),
        EmptyCause::Hidden,
    ];
    for cause in causes {
        let (title, hint) = cause.text();
        assert_ne!(title, network, "{cause:?}");
        assert!(!title.is_empty() && !hint.is_empty(), "{cause:?}");
    }
    assert!(EmptyCause::Filter(StreamFilter::Tag("#Mind".into())).text().0.contains("#Mind"));
    assert!(EmptyCause::Day(day()).is_filtered() && !EmptyCause::Tab(FeedTab::Inbox).is_filtered());
}

#[test]
fn a_filter_offers_to_clear_it_and_an_empty_network_to_write() {
    let on_empty: super::EmptyCallback = std::rc::Rc::new(|_, _, _| {});
    let id = |cause: EmptyCause| cause.action(Some(&on_empty)).map(|action| action.id);
    assert_eq!(id(EmptyCause::Filter(StreamFilter::Tag("#Mind".into()))), Some(crate::ui::dev_ids::FEED_EMPTY_CLEAR));
    assert_eq!(id(EmptyCause::Day(day())), Some(crate::ui::dev_ids::FEED_EMPTY_CLEAR));
    assert_eq!(id(EmptyCause::Tab(FeedTab::Inbox)), Some(crate::ui::dev_ids::FEED_EMPTY_SHOW_ALL));
    assert_eq!(id(EmptyCause::Network), Some(crate::ui::dev_ids::FEED_EMPTY_WRITE));
    assert!(EmptyCause::Day(day()).action(None).is_none(), "nothing to press without the shell");
}
