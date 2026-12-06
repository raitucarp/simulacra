//! The Publications place: the user's publications, and the Arrange screen of one, with the
//! Shelf (posts to pick), the Chain (their order, nesting and roles) and a live Preview in
//! the chosen template. Publish ▸ writes it in a format to a folder, a git repository or
//! GitHub Pages; each publish is kept as a release.

mod chain;
mod chain_row;
mod events;
mod list;
mod menus;
mod meta;
mod preview;
mod preview_page;
mod shelf;
mod templates;
mod top_bar;
#[cfg(test)]
mod tests;

pub use events::{send, ChainEvent, PostPublishEvent, PublishAction, PublishEvent, PreviewTab, ShelfSource};
pub use menus::{format_icon, publish_menu};

use crate::domain::data::history::SemVer;
use crate::domain::publish::{Book, EntryRole, TemplateKey};
use crate::domain::PostId;
use crate::theme::ThemeTokens;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use gpui_kit::component::input::InputState;
use gpui_kit::*;

/// One publication of the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PubCard {
    pub id: PostId,
    pub title: String,
    pub subtitle: String,
    pub template: TemplateKey,
    pub entries: usize,
    /// The latest release's version and when, if it was ever published.
    pub released: Option<(SemVer, String)>,
}

/// What a chain row holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowKind {
    Post,
    Separator,
    Note,
}

/// One entry of the chain as its row shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChainRow {
    pub index: usize,
    pub depth: u8,
    pub role: EntryRole,
    pub kind: RowKind,
    pub title: String,
    pub number: Option<String>,
    /// The version the post is pinned to, and every version it has kept.
    pub pinned: Option<SemVer>,
    pub versions: Vec<SemVer>,
    /// The post is gone (or locked): it is left out of the output.
    pub missing: bool,
}

/// One post the Shelf offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShelfRow {
    pub id: PostId,
    pub title: String,
    pub meta: String,
    /// Already in the chain.
    pub added: bool,
}

/// The Shelf: where posts come from, the choices of that source and its posts.
pub struct ShelfView {
    pub source: ShelfSource,
    /// The collections, tags or threads to pick from (key, label), and the one picked.
    pub choices: Vec<(String, String)>,
    pub picked: Option<String>,
    pub rows: Vec<ShelfRow>,
    pub query: Entity<InputState>,
}

/// One release of the publication.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseRow {
    pub index: usize,
    pub version: SemVer,
    pub when: String,
    pub format: crate::domain::publish::FormatKey,
    pub target: crate::domain::publish::TargetKind,
    pub place: String,
}

/// The metadata sheet's fields.
pub struct MetaInputs {
    pub title: Entity<InputState>,
    pub subtitle: Entity<InputState>,
    pub author: Entity<InputState>,
    pub language: Entity<InputState>,
    pub licence: Entity<InputState>,
    pub cover: Option<String>,
}

/// The Arrange screen of one publication.
pub struct ArrangeView<'a> {
    pub id: PostId,
    pub title: String,
    pub template: TemplateKey,
    pub rows: Vec<ChainRow>,
    pub shelf: ShelfView,
    pub book: Book,
    pub tab: PreviewTab,
    pub releases: Vec<ReleaseRow>,
    /// What changed since the last release, in words (`None`: nothing).
    pub changes: Option<String>,
    pub templates_open: bool,
    pub meta: Option<&'a MetaInputs>,
    pub interlude: Entity<InputState>,
}

/// What the place shows.
pub struct PublishView<'a> {
    pub list: Vec<PubCard>,
    pub arrange: Option<ArrangeView<'a>>,
    pub on_event: PublishAction,
}

/// The place: the Arrange screen of the open publication, else the list.
pub fn render_publish_page(view: PublishView<'_>, theme: &ThemeTokens) -> AnyElement {
    let body = match &view.arrange {
        Some(arrange) => top_bar::render_arrange(arrange, &view.on_event, theme),
        None => list::render_list(&view, theme),
    };
    div().dev_id(dev_ids::PUBLISH).size_full().bg(theme.bg_app).flex().flex_col().child(body).into_any_element()
}
