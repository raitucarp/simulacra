//! P18 (U-46, U-47): the next step an empty stream offers, by its cause. A filter that hides
//! posts gets "Clear filters" (the search and the day together), an empty tab gets "Show all"
//! (back to For you), and a network with nothing to show gets "Write your first thought".

use super::EmptyCause;
use crate::ui::components::ArtAction;
use crate::ui::dev_ids;
use crate::ui::features::command_palette::CommandId;
use crate::ui::icons::LucideIcon;
use gpui_kit::{App, Window};
use rust_i18n::t;
use std::rc::Rc;

/// What the empty stream's button asks the shell to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmptyAction {
    /// Clears the search (a `#tag` or words) and the day filter.
    ClearFilters,
    /// Back to the For you tab.
    ShowAll,
}

/// Runs an [`EmptyAction`] in the shell.
pub type EmptyCallback = Rc<dyn Fn(EmptyAction, &mut Window, &mut App)>;

fn send(on_empty: Option<&EmptyCallback>, action: EmptyAction) -> Option<impl Fn(&mut Window, &mut App) + 'static> {
    let on_empty = on_empty?.clone();
    Some(move |window: &mut Window, cx: &mut App| on_empty(action, window, cx))
}

impl EmptyCause {
    /// The empty state's button (`on_empty` runs the ones the shell handles).
    pub fn action(&self, on_empty: Option<&EmptyCallback>) -> Option<ArtAction> {
        match self {
            Self::Filter(_) | Self::Day(_) => send(on_empty, EmptyAction::ClearFilters).map(|run| ArtAction::new(dev_ids::FEED_EMPTY_CLEAR, LucideIcon::X, t!("empty.feed.clear"), run)),
            Self::Tab(_) => send(on_empty, EmptyAction::ShowAll).map(|run| ArtAction::new(dev_ids::FEED_EMPTY_SHOW_ALL, LucideIcon::Rows3, t!("empty.feed.show_all"), run)),
            Self::Hidden => Some(ArtAction::command(dev_ids::FEED_EMPTY_WRITE, LucideIcon::Pencil, t!("empty.feed.write"), CommandId::NewThread)),
            Self::Network => Some(ArtAction::command(dev_ids::FEED_EMPTY_WRITE, LucideIcon::Pencil, t!("empty.feed.write_first"), CommandId::NewThread)),
        }
    }
}
