//! Everything a click or a key asks the docs screen to do, and the action that opens the docs
//! from anywhere in the app.

use crate::docs::LearnTopic;
use gpui_kit::{Action, App, Window};
use std::rc::Rc;

/// Opens the docs on the page a "Learn more" link is about; the shell's root handles it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Action)]
#[action(namespace = simulacra, no_json)]
pub struct OpenDocsPage(pub LearnTopic);

/// What the screen is asked to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DocsAction {
    /// Follow the numbered link of the open page.
    FollowLink(usize),
    /// Follow a link of the tree.
    FollowHref(String),
    /// Open a page at its top, or at a section.
    Open { slug: String, anchor: Option<String> },
    /// Open a page where it was read to.
    Resume(String),
    /// Scroll to a section of the open page.
    Section(String),
    /// Show the numbered panel of a tab group.
    Tab(String, usize),
    /// Open or close an accordion.
    Accordion(String),
    /// Fold or unfold a folder of the tree.
    Folder(String),
    /// Show a capture larger.
    Zoom { id: String, alt: String },
    CloseZoom,
    Back,
    Forward,
    /// Show or hide the tree drawer.
    Drawer,
    /// Fold or unfold the contents under the title.
    Contents,
    /// Open the numbered search result.
    Result(usize),
}

/// Hands an action to the screen.
pub type Send = Rc<dyn Fn(DocsAction, &mut Window, &mut App)>;
