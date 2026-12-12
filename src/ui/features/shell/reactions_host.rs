//! Reactions wiring of the shell (epic R): which card the emoji picker is open on, its
//! search field and tab, and what it remembers (recent emoji and skin tone, saved in the
//! vault's settings) and the clap button being held.

use super::view::AppView;
use crate::domain::emoji::PickerMemory;
use crate::domain::PostId;
use crate::state::AppState;
use crate::storage::SettingKey;
use crate::ui::features::reactions::PickerTab;
use gpui_kit::component::input::InputState;
use gpui_kit::*;
use rust_i18n::t;
use std::time::Instant;

/// Everything the reactions keep in the shell.
pub struct ReactionsHost {
    /// The post whose picker is open.
    pub open: Option<PostId>,
    pub search: Entity<InputState>,
    /// P15: the emoji cells' focus and the grid's scroll (see `PickerView`).
    pub cells: std::rc::Rc<[FocusHandle]>,
    pub scroll: ScrollHandle,
    /// What had the keyboard when the picker opened; it gets it back when the picker closes.
    pub opener: Option<WeakFocusHandle>,
    pub tab: PickerTab,
    pub memory: PickerMemory,
    /// The clap button being held down (R7), with the task timing its burst.
    pub hold: Option<ClapHold>,
}

/// A press on a clap button: where, whether Alt was held, since when, and how many claps
/// its burst has given so far. Dropping it stops the burst's timer.
pub struct ClapHold {
    pub post: PostId,
    pub alt: bool,
    pub started: Instant,
    pub given: u32,
    pub _task: Task<()>,
}

impl ReactionsHost {
    /// Reads the picker's memory and creates its search field.
    pub(super) fn new(state: &AppState, window: &mut Window, cx: &mut Context<AppView>) -> Self {
        let saved = state.db.as_ref().and_then(|db| db.get_setting(SettingKey::EmojiPicker).ok().flatten());
        let memory = saved.and_then(|json| serde_json::from_str::<PickerMemory>(&json).ok()).unwrap_or_default().validated();
        let placeholder = t!("reactions.picker.search_placeholder").to_string();
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));
        let tab = if memory.recent.is_empty() { PickerTab::Group(crate::domain::emoji::EmojiGroup::SmileysEmotion) } else { PickerTab::Recent };
        let most = crate::domain::emoji::EmojiGroup::ALL.into_iter().map(|group| crate::domain::emoji::group_emoji(group).len()).chain([crate::domain::emoji::SEARCH_LIMIT, crate::domain::emoji::RECENT_LIMIT]).max().unwrap_or_default();
        let cells = (0..most).map(|_| cx.focus_handle()).collect();
        Self { open: None, search, cells, scroll: ScrollHandle::new(), opener: None, tab, memory, hold: None }
    }

    /// U-27: the picker gives the keyboard back to its opener when it closes holding it (or
    /// leaving nothing focused); a click elsewhere keeps the keyboard where it went.
    pub(super) fn return_focus(&mut self, window: &mut Window, cx: &mut App) {
        let held = window.focused(cx).is_none_or(|focused| focused == self.search.focus_handle(cx) || self.cells.contains(&focused));
        if let Some(opener) = self.opener.take().and_then(|weak| weak.upgrade()).filter(|_| held) {
            window.focus(&opener, cx);
        }
    }

    /// Saves what the picker remembers.
    pub(super) fn save_memory(&self, state: &AppState) {
        let (Some(db), Ok(json)) = (state.db.as_ref(), serde_json::to_string(&self.memory)) else { return };
        if let Err(err) = db.set_setting(SettingKey::EmojiPicker, &json) {
            eprintln!("simulacra: emoji picker memory not saved: {err}");
        }
    }
}
