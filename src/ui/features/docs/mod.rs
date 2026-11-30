//! The in-app documentation (WS6): the website's pages (`crate::docs`), read inside the app.
//!
//! - [`panel`]: the screen's view: the open page, the tree, the search and the visits.
//! - [`rows`] / [`columns`]: a page as the rows of a virtualized list.
//! - [`tree_rows`] / [`history`] / [`links`] / [`reveal`] / [`layout`]: the pure parts of moving around.
//! - [`actions`]: what a click or key asks for, and [`OpenDocsPage`], which opens the docs from
//!   anywhere.
//! - [`learn_more`]: the "Learn more" link and what it is about in Settings.
//! - `render`: drawing it all.

mod actions;
mod columns;
mod history;
mod icons;
mod layout;
mod learn_more;
mod links;
mod panel;
mod render;
mod reveal;
mod rows;
mod table_rows;
#[cfg(test)]
mod tests;
mod tree_rows;

pub use actions::OpenDocsPage;
pub use learn_more::{learn_item, learn_more, topic_of_place, topic_of_row, topic_of_tab};
pub use panel::{init_key_bindings, DocsPanel};
