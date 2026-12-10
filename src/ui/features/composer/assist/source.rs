//! Where the popover's rows and the links' labels come from, and how live tokens are named.

use crate::domain::compose::assist::{Candidate, TriggerKind};
use gpui_kit::{App, Global};
use std::rc::Rc;

/// Where the popover's rows and the links' labels come from (the shell, over the store).
pub trait AssistSource {
    /// Everything that may be offered for `kind`, best first (ranking keeps that order on ties).
    fn candidates(&self, kind: TriggerKind, cx: &App) -> Vec<Candidate>;
    /// What a `[[target]]` reads as in the editor (the linked post's opening words).
    fn link_label(&self, target: &str, cx: &App) -> Option<String>;
}

/// The app's [`AssistSource`]; without it the popover stays closed and links show as written.
pub struct AssistSources(pub Rc<dyn AssistSource>);

impl Global for AssistSources {}

/// The id prefix of each kind of live token (the renderer styles by it).
pub(super) const MENTION_TOKEN: &str = "mention:";
pub(super) const TAG_TOKEN: &str = "tag:";
pub(super) const LINK_TOKEN: &str = "link:";
