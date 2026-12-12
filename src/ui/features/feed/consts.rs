//! Named constants for the main feed: windowing, layout sizes, element ids, and labels.

/// Default initial window size for the main timeline stream.
pub const DEFAULT_FEED_WINDOW_SIZE: usize = 8;
/// Number of additional thoughts to load when expanding the timeline stream.
pub const FEED_WINDOW_INCREMENT: usize = 12;
/// Direct replies shown in the focus thread inspector before "show more".
pub const MAX_INSPECTOR_REPLIES: usize = 4;
/// Replies shown under each direct reply (one nesting level) before "show more".
pub const MAX_INSPECTOR_NESTED_REPLIES: usize = 1;
/// P19: reply rows an expanded thread shows per page (a long thread pages, it never renders whole).
pub const INSPECTOR_REPLY_PAGE: usize = 40;
/// P19: the deepest indented reply level; deeper replies line up there with "Replying to".
pub const MAX_THREAD_DEPTH: usize = 3;

/// Element id of the stream / inspector resizable group.
pub(crate) const TIMELINE_RESIZABLE_ID: &str = "timeline-stream-inspector-resizable";
/// Element id of the stream / inspector stack of the compact layout (sizes persist apart).
pub(crate) const TIMELINE_STACKED_ID: &str = "timeline-stream-inspector-stacked";
/// Element ids of the frame board / inspector split, side by side and stacked (frames).
pub(crate) const TIMELINE_BOARD_ID: &str = "timeline-board-inspector-resizable";
pub(crate) const TIMELINE_BOARD_STACKED_ID: &str = "timeline-board-inspector-stacked";
/// Element id of the scrollable focus thread body.
pub(crate) const INSPECTOR_SCROLL_ID: &str = crate::ui::dev_ids::THREAD_SCROLL;
/// Element id of the load-more container.
pub(crate) const LOAD_MORE_CONTAINER_ID: &str = "feed-load-more-container";
/// Element id of the load-more button.
pub(crate) const LOAD_MORE_BUTTON_ID: &str = "btn-load-more-posts";
/// Element id of the inspector "show more / fewer replies" button.
pub(crate) const TOGGLE_REPLIES_BUTTON_ID: &str = crate::ui::dev_ids::THREAD_REPLIES_TOGGLE;
/// Element id of the expanded inspector's "show more replies" button.
pub(crate) const MORE_REPLIES_BUTTON_ID: &str = crate::ui::dev_ids::THREAD_MORE_REPLIES;
/// Element id prefix of the stream tabs (suffixed with the tab position).
pub(crate) const STREAM_TAB_ID: &str = "stream-tab";
/// Element id of the "For you" order switch.
pub(crate) const FEED_ORDER_ID: &str = "stream-order";
/// Element id of the inspector quick reply button.
pub(crate) const QUICK_REPLY_BUTTON_ID: &str = "btn-quick-reply-thread";
