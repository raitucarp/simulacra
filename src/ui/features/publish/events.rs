//! Everything the Publications place asks the shell to do.

use crate::domain::data::history::SemVer;
use crate::domain::document::CollectionId;
use crate::domain::publish::{EntryRole, FormatKey, TargetKind, TemplateKey};
use crate::domain::PostId;
use gpui_kit::*;
use std::rc::Rc;

/// The three previews.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PreviewTab {
    #[default]
    Print,
    Ebook,
    Web,
}

impl PreviewTab {
    pub const ALL: [Self; 3] = [Self::Print, Self::Ebook, Self::Web];

    pub const fn key(self) -> &'static str {
        match self {
            Self::Print => "print",
            Self::Ebook => "ebook",
            Self::Web => "web",
        }
    }
}

/// Where the Shelf takes posts from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ShelfSource {
    #[default]
    Collection,
    Search,
    Tag,
    Thread,
}

impl ShelfSource {
    pub const ALL: [Self; 4] = [Self::Collection, Self::Search, Self::Tag, Self::Thread];

    pub const fn key(self) -> &'static str {
        match self {
            Self::Collection => "collection",
            Self::Search => "search",
            Self::Tag => "tag",
            Self::Thread => "thread",
        }
    }
}

/// A change to the chain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChainEvent {
    Add(PostId),
    /// Every post of the shelf's pick (a collection drags in as a block).
    AddAll,
    /// A shelf post dropped onto the chain before entry `at`.
    DropPost { post: PostId, at: usize },
    Move { from: usize, to: usize },
    /// P15: one place up or down (with what is nested under it).
    MoveUp(usize),
    MoveDown(usize),
    Indent(usize),
    Outdent(usize),
    Role(usize, EntryRole),
    Pin(usize, Option<SemVer>),
    Remove(usize),
    AddSeparator,
    AddInterlude,
}

/// Everything the place asks the shell to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PublishEvent {
    New,
    Open(PostId),
    Close,
    Delete(PostId),
    Source(ShelfSource),
    Pick(String),
    Chain(ChainEvent),
    Template(TemplateKey),
    ToggleTemplates,
    ToggleMeta,
    PickCover,
    ClearCover,
    SaveMeta,
    Tab(PreviewTab),
    Publish(FormatKey, TargetKind),
    /// Publishes release `n` again, as it was published (its format and place).
    Republish(usize),
}

/// A post's or a collection's way into a publication (post menu, collection menu).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PostPublishEvent {
    AddPost { post: PostId, publication: PostId },
    NewWithPost(PostId),
    AddCollection { collection: CollectionId, publication: PostId },
    NewFromCollection(CollectionId),
}

pub type PublishAction = Rc<dyn Fn(PublishEvent, &mut Window, &mut App) + 'static>;

/// A click that sends `event`.
pub fn send(on_event: &PublishAction, event: PublishEvent) -> impl Fn(&mut Window, &mut App) + 'static {
    let on_event = on_event.clone();
    move |window, cx| on_event(event.clone(), window, cx)
}
