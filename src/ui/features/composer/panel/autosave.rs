//! Draft autosave (U-02). While the window is open, every change starts the autosave clock
//! (Settings › Writing › "Autosave drafts every"); when it runs out the thread as it stands
//! ([`ComposerDraft`]) goes to the shell, which keeps it in the vault under the window's
//! place: a new thread, or a reply, quote or edit of one post. Posting, emptying the window or
//! discarding it forgets the draft; "Save draft" on closing keeps it. A thread with the lock
//! row open is never kept, so no locked text and no password is ever written out.
//!
//! Opening the window in a place with a kept draft offers it back (see `restore`): until the
//! user answers, nothing new is saved over it.

use super::super::modal::ComposerModalMode;
use super::{ComposerDraft, ComposerModalEvent, ComposerModalPanel};
use crate::domain::drafts::DraftPlace;
use gpui_kit::*;

/// What the shell does with the window's draft.
#[derive(Debug, Clone, PartialEq)]
pub enum DraftNote {
    /// Keep this draft for its place.
    Keep(DraftPlace, Box<ComposerDraft>),
    /// Nothing to keep for this place (posted, emptied, discarded, or locked).
    Forget(DraftPlace),
    /// The offered draft was discarded on purpose; it can still be brought back with Undo.
    Discarded(DraftPlace, Box<ComposerDraft>, jiff::Timestamp),
    /// The window opened in this place: offer its kept draft, if there is one.
    Opened(DraftPlace),
}

/// Where a draft written in `mode` is kept: replies, quotes and edits by their post.
pub fn place_of(mode: &ComposerModalMode) -> DraftPlace {
    match mode {
        ComposerModalMode::NewThread => DraftPlace::Thread,
        ComposerModalMode::Reply(parent) => DraftPlace::Reply(parent.post.id.clone()),
        ComposerModalMode::Quote(quoted) => DraftPlace::Quote(quoted.post.id.clone()),
        ComposerModalMode::Edit(target) => DraftPlace::Edit(target.post.id.clone()),
    }
}

impl ComposerModalPanel {
    /// Where the open window's draft is kept.
    pub fn draft_place(&self) -> DraftPlace {
        place_of(&self.mode)
    }

    /// Takes the autosave interval from Settings › Writing.
    pub fn set_autosave_seconds(&mut self, seconds: u32) {
        self.autosave.set_seconds(seconds);
    }

    /// What to keep right now; `None` while closed or while a kept draft waits for an answer.
    pub fn draft_note(&self, cx: &App) -> Option<DraftNote> {
        if !self.is_open || self.offer.is_some() {
            return None;
        }
        let place = self.draft_place();
        if self.lock.open || !self.has_changes(cx) {
            return Some(DraftNote::Forget(place));
        }
        Some(DraftNote::Keep(place, Box::new(self.capture(cx))))
    }

    /// Something changed: saves once the interval has passed.
    pub(super) fn on_change(&mut self, cx: &mut Context<Self>) {
        if self.is_open {
            self.autosave.touch(cx, Self::autosave_now);
        }
    }

    /// Hands the draft to the shell, unless it is what was handed last.
    pub(super) fn autosave_now(&mut self, cx: &mut Context<Self>) {
        self.autosave.saved();
        let Some(note) = self.draft_note(cx) else { return };
        if self.last_note.as_ref() != Some(&note) {
            self.last_note = Some(note.clone());
            cx.emit(ComposerModalEvent::Draft(note));
        }
    }

    /// Closing: hands over the draft as it stands when `keep` ("Save draft"), else forgets it
    /// (it was posted, discarded, or held nothing); a kept draft still waiting for an answer
    /// stays as it is.
    pub(super) fn settle_draft(&mut self, keep: bool, cx: &mut Context<Self>) {
        let note = match self.draft_note(cx) {
            Some(DraftNote::Keep(place, _)) if !keep => Some(DraftNote::Forget(place)),
            note => note,
        };
        if let Some(note) = note {
            cx.emit(ComposerModalEvent::Draft(note));
        }
        (self.offer, self.last_note) = (None, None);
        self.autosave.saved();
    }

    /// Whether closing can offer "Save draft": nothing locked, nothing waiting for an answer.
    pub(super) fn can_keep_draft(&self) -> bool {
        !self.lock.open && self.offer.is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::place_of;
    use crate::domain::drafts::DraftPlace;
    use crate::domain::{AuthoredPost, Post, PostId, Profile};
    use crate::ui::features::composer::ComposerModalMode;

    fn target(id: &str) -> Box<AuthoredPost> {
        let post = Post::create(id, "net", "user_main", "a post").expect("post");
        Box::new(AuthoredPost::new(post, Profile::new_primary("user_main", "Sam", "@sam")))
    }

    #[test]
    fn replies_quotes_and_edits_are_kept_by_their_post() {
        assert_eq!(place_of(&ComposerModalMode::NewThread), DraftPlace::Thread);
        assert_eq!(place_of(&ComposerModalMode::Reply(target("a"))), DraftPlace::Reply(PostId::new("a")));
        assert_ne!(place_of(&ComposerModalMode::Reply(target("a"))), place_of(&ComposerModalMode::Reply(target("b"))));
        assert_eq!(place_of(&ComposerModalMode::Quote(target("a"))), DraftPlace::Quote(PostId::new("a")));
        assert_eq!(place_of(&ComposerModalMode::Edit(target("a"))), DraftPlace::Edit(PostId::new("a")));
    }
}
