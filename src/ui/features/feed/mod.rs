//! Center timeline feed featuring:
//! 1. Threads-style Main Dialectic Stream ("For you" / "Dialectic")
//! 2. Focus Thread & Epistemic Inspector (replacing redundant second timeline)
//! 3. Resizable split panels using gpui-kit h_resizable
//! 4. 100% tokenized via ThemeTokens (colors, typography, spacing, radii)

mod callbacks;
mod consts;
mod end_card; // N4
mod failed_run; // U-13: runs whose model call failed
pub mod filter; // the chip naming a tag or search filter, and honest empty states
mod inspector;
mod inspector_links; // N1, P19: "Links here"
mod inspector_tree; // P19: the reply tree
mod inspector_gone; // #456, P19: a parent no longer here
mod inspector_margin; // N2
mod inspector_answers; // N9
mod inspector_rules; // if-then posts
mod inspector_depth; // N5
mod inspector_grounding;
mod inspector_start; // P18: the first steps of an empty network
mod inspector_header;
mod inspector_mode_toggle;
mod inspector_views; // epic W
pub mod inspector_outline;
mod inspector_related;
mod inspector_replies;
mod inputs;
mod load_more;
mod params;
mod render;
mod stream;
mod stream_keys; // P14: the stream's keyboard
mod stream_rows;
mod stream_header;
mod threadline;
mod timeline;

pub use consts::{
    DEFAULT_FEED_WINDOW_SIZE, FEED_WINDOW_INCREMENT, MAX_INSPECTOR_NESTED_REPLIES,
    MAX_INSPECTOR_REPLIES,
};
pub use params::{
    CycleProfileCallback, DeletePostCallback, FeedDiscovery, FeedOrder, FeedParams, SelectFeedOrderCallback, LikePostCallback, LoadMoreCallback, PostActionCallback, QuotePostCallback, ReplyPostCallback, RepostPostCallback,
    SelectFeedTabCallback, SelectPostCallback, ToggleRepliesCallback, LearnPostCallback, LearningPosts,
};
pub use render::render_main_feed;
#[cfg(test)]
pub(crate) use inspector_views::thread_posts; // epic W: the views tests build threads
pub use end_card::EndCard; // N4
pub use failed_run::{FailedRows, FailedRunAction, FailedRunEvent, FailedRunRow};
pub use stream::{FeedReader, StreamInputs, StreamRows};
pub use stream_keys::{stream_action, StreamFocus, StreamKey, StreamKeyCallback, STREAM_KEY_PREDICATE};
pub use threadline::compute_stream_threadline_style;
