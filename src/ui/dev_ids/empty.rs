//! Empty states with a next step (P18, U-46, U-47): the buttons of each illustrated state, the
//! inspector's first steps on an empty network and the "No replies yet" card.

/// The stream's empty state: "Clear filters", "Show all" and "Write your first thought".
pub const FEED_EMPTY_CLEAR: &str = "feed-empty-clear";
pub const FEED_EMPTY_SHOW_ALL: &str = "feed-empty-show-all";
pub const FEED_EMPTY_WRITE: &str = "feed-empty-write";
/// The inspector of an empty network and its first steps.
pub const INSPECTOR_START: &str = "inspector-start";
pub const INSPECTOR_START_WRITE: &str = "inspector-start-write";
pub const INSPECTOR_START_AGENT: &str = "inspector-start-agent";
pub const INSPECTOR_START_MODEL: &str = "inspector-start-model";
pub const INSPECTOR_START_SOURCE: &str = "inspector-start-source";
/// The "No replies yet" card under a post nobody has answered, and its buttons.
pub const GROUNDING_CARD: &str = "grounding-card";
pub const GROUNDING_ASK: &str = "grounding-ask";
pub const GROUNDING_AUTONOMY: &str = "grounding-autonomy";
pub const GROUNDING_CONNECT: &str = "grounding-connect";
pub const GROUNDING_AGENT: &str = "grounding-agent";
pub const GROUNDING_SETTINGS: &str = "grounding-settings";
/// The Search page's "Remove filters" and "Clear search" when nothing matched.
pub const SEARCH_EMPTY_FILTERS: &str = "search-empty-filters";
pub const SEARCH_EMPTY_CLEAR: &str = "search-empty-clear";
/// The next step of the other empty places.
pub const GRAPH_EMPTY_WRITE: &str = "graph-empty-write";
pub const INSIGHTS_EMPTY_WRITE: &str = "insights-empty-write";
pub const INSIGHTS_EMPTY_IMPORT: &str = "insights-empty-import";
pub const FRAMES_EMPTY_NEW: &str = "frames-empty-new";
pub const RULES_EMPTY_NEW: &str = "rules-empty-new";
pub const PUBLISH_EMPTY_NEW: &str = "publish-empty-new";
/// "Add a source" and "Create an agent" under the sidebar's empty Sources and Members.
pub const SIDEBAR_EMPTY_SOURCES: &str = "sidebar-empty-sources";
pub const SIDEBAR_EMPTY_MEMBERS: &str = "sidebar-empty-members";

/// Every id above (chained to the catalogue by the capture targets).
pub const EMPTY_IDS: &[&str] = &[
    FEED_EMPTY_CLEAR, FEED_EMPTY_SHOW_ALL, FEED_EMPTY_WRITE, INSPECTOR_START, INSPECTOR_START_WRITE, INSPECTOR_START_AGENT, INSPECTOR_START_MODEL, INSPECTOR_START_SOURCE,
    GROUNDING_CARD, GROUNDING_ASK, GROUNDING_AUTONOMY, GROUNDING_CONNECT, GROUNDING_AGENT, GROUNDING_SETTINGS, SEARCH_EMPTY_FILTERS, SEARCH_EMPTY_CLEAR,
    GRAPH_EMPTY_WRITE, INSIGHTS_EMPTY_WRITE, INSIGHTS_EMPTY_IMPORT, FRAMES_EMPTY_NEW, RULES_EMPTY_NEW, PUBLISH_EMPTY_NEW, SIDEBAR_EMPTY_SOURCES, SIDEBAR_EMPTY_MEMBERS,
];
