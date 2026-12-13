//! What narrows the stream, said out loud: a `#tag` or search words get a chip above it (a
//! hashtag click used to hide posts through a field in a sidebar tab that is often closed),
//! and an empty stream names its real cause instead of blaming the network.

use crate::state::FeedTab;
use crate::theme::ThemeTokens;
use crate::ui::components::{DevId, KeyboardStop};
use crate::ui::dev_ids;
use crate::ui::features::day_filter::{chip_clear, filter_chip, format_day, ClearDayFilterCallback};
use crate::ui::icons::LucideIcon;
use gpui_kit::*;
use jiff::civil::Date;
use rust_i18n::t;

const CHIP_ID: &str = "feed-stream-filter-chip";

/// A search narrowing the stream: one `#tag`, or other words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StreamFilter {
    Tag(String),
    Words(String),
}

impl StreamFilter {
    /// The filter the search `query` sets; `None` while it is blank.
    pub fn of(query: &str) -> Option<Self> {
        let query = query.trim();
        if query.is_empty() {
            return None;
        }
        let lone_tag = query.strip_prefix('#').is_some_and(|rest| !rest.is_empty() && !rest.contains(char::is_whitespace));
        Some(if lone_tag { Self::Tag(query.to_string()) } else { Self::Words(query.to_string()) })
    }

    /// "Tagged #Mind" or "Matching “words”".
    pub fn label(&self) -> String {
        match self {
            Self::Tag(tag) => t!("feed.filter_tagged", tag = tag).to_string(),
            Self::Words(words) => t!("feed.filter_matching", words = words).to_string(),
        }
    }
}

/// Why the stream shows nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum EmptyCause {
    /// A tag or a search matches no post.
    Filter(StreamFilter),
    /// Nothing was posted on the day the feed is narrowed to.
    Day(Date),
    /// The tab (Dialectic, Inbox, Feelings) holds nothing yet.
    Tab(FeedTab),
    /// The network has posts, but none belongs in the stream (archived, in the garden, a
    /// frame's piece or an alchemy graph).
    Hidden,
    /// The network has no posts at all.
    #[default]
    Network,
}

impl EmptyCause {
    /// The cause given the search `query`, the day filter, the stream tab and whether the
    /// network holds any post (`has_posts`), narrowest first.
    pub fn of(query: &str, day: Option<Date>, tab: FeedTab, has_posts: bool) -> Self {
        match (StreamFilter::of(query), day, tab) {
            (Some(filter), _, _) => Self::Filter(filter),
            (None, Some(day), _) => Self::Day(day),
            (None, None, FeedTab::ForYou) if has_posts => Self::Hidden,
            (None, None, FeedTab::ForYou) => Self::Network,
            (None, None, tab) => Self::Tab(tab),
        }
    }

    /// Whether a filter hides posts that exist (a "no results" picture, not "nothing yet").
    pub fn is_filtered(&self) -> bool {
        matches!(self, Self::Filter(_) | Self::Day(_))
    }

    /// The empty state's title and hint.
    pub fn text(&self) -> (String, String) {
        let (title, hint) = match self {
            Self::Filter(StreamFilter::Tag(tag)) => (t!("feed.empty_tag", tag = tag), t!("feed.empty_filter_hint")),
            Self::Filter(StreamFilter::Words(words)) => (t!("feed.empty_words", words = words), t!("feed.empty_filter_hint")),
            Self::Day(day) => (t!("feed.empty_day", date = format_day(*day)), t!("feed.empty_day_hint")),
            Self::Tab(FeedTab::Dialectic) => (t!("feed.empty_dialectic"), t!("feed.empty_tab_hint")),
            Self::Tab(FeedTab::Inbox) => (t!("feed.empty_inbox"), t!("feed.empty_tab_hint")),
            Self::Tab(FeedTab::Feelings) => (t!("feed.empty_feelings"), t!("feed.empty_tab_hint")),
            Self::Hidden => (t!("empty.feed.hidden"), t!("empty.feed.hidden_hint")),
            Self::Tab(FeedTab::ForYou) | Self::Network => (t!("feed.no_posts"), t!("art.feed_empty_hint")),
        };
        (title.to_string(), hint.to_string())
    }
}

/// The dismissible "Tagged #Mind ×" (or "Matching “words” ×") chip; `on_clear` clears the search.
pub fn render_stream_filter_chip(filter: &StreamFilter, on_clear: ClearDayFilterCallback, theme: &ThemeTokens) -> AnyElement {
    let icon = match filter {
        StreamFilter::Tag(_) => LucideIcon::Hash,
        StreamFilter::Words(_) => LucideIcon::Search,
    };
    let clear = chip_clear(theme).dev_id(dev_ids::FEED_FILTER_CLEAR).pressable(theme, t!("a11y.clear_filter").to_string(), std::rc::Rc::new(move |window, cx| on_clear(window, cx)));
    filter_chip(CHIP_ID, icon, filter.label(), clear, theme).into_any_element()
}

mod actions; // P18: what an empty stream offers to do
pub use actions::{EmptyAction, EmptyCallback};

#[cfg(test)]
mod tests;
