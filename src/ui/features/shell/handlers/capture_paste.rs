//! Paste anywhere (U-08): Ctrl+V with no field focused. Copied files open the import sheet as
//! before; copied text or an image shows in a chip at the foot of the window and reaches the
//! Inbox only on Save (or Enter); Dismiss (or Esc) lets it go. A stray paste used to store
//! whatever was on the clipboard, a password included, as a searchable post at once.

use super::super::binder::Binder;
use super::super::import_state::Pasted;
use super::super::view::AppView;
use crate::ui::features::import::{PasteChip, PastePreview};
use gpui_kit::*;
use std::rc::Rc;
use std::sync::Arc;

/// Characters of copied text the chip shows.
const PREVIEW_CHARS: usize = 160;

/// The start of `text` as the chip shows it: trimmed, cut at [`PREVIEW_CHARS`] with "…".
fn paste_preview(text: &str) -> String {
    let text = text.trim();
    let mut preview: String = text.chars().take(PREVIEW_CHARS).collect();
    if text.chars().count() > PREVIEW_CHARS {
        preview.push('…');
    }
    preview
}

impl AppView {
    /// Paste with nothing focused: files open the import sheet; text or an image is offered to
    /// the Inbox.
    pub(crate) fn paste_anywhere(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(item) = cx.read_from_clipboard() else { return };
        let Some(entry) = item.entries().first().cloned() else { return };
        match entry {
            ClipboardEntry::ExternalPaths(paths) => self.import_paths(paths.paths().to_vec(), window, cx),
            ClipboardEntry::Image(image) => self.offer_paste(Pasted::Image(Arc::new(image)), window, cx),
            ClipboardEntry::String(text) if crate::state::AppState::is_capturable(text.text()) => {
                self.offer_paste(Pasted::Text(text.text().to_string()), window, cx);
            }
            ClipboardEntry::String(_) => {}
        }
    }

    /// Shows the chip (a newer paste replaces the one waiting) and gives it the keyboard.
    fn offer_paste(&mut self, pasted: Pasted, window: &mut Window, cx: &mut Context<Self>) {
        self.import.pasted = Some(pasted);
        window.focus(&self.import.paste_focus, cx);
        cx.notify();
    }

    /// Save: what the chip shows goes to the Inbox.
    fn save_paste(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(pasted) = self.import.pasted.take() else { return };
        window.focus(&self.palette.shell_focus, cx);
        match pasted {
            Pasted::Image(image) => self.capture_image(&image, window, cx),
            Pasted::Text(text) => {
                self.capture_text(&text, window, cx);
            }
        }
        cx.notify();
    }

    /// Dismiss: nothing is stored.
    pub(in crate::ui::features::shell) fn dismiss_paste(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.import.pasted.take().is_some() {
            window.focus(&self.palette.shell_focus, cx);
            cx.notify();
        }
    }

    /// The chip, while a paste waits.
    pub(in crate::ui::features::shell) fn paste_chip(&self, bind: &Binder) -> Option<PasteChip> {
        let preview = match self.import.pasted.as_ref()? {
            Pasted::Text(text) => PastePreview::Text(paste_preview(text)),
            Pasted::Image(image) => PastePreview::Image(image.clone()),
        };
        Some(PasteChip {
            theme: self.theme.clone(),
            preview,
            focus: self.import.paste_focus.clone(),
            on_save: Rc::new(bind.act(Self::save_paste)),
            on_dismiss: Rc::new(bind.act(Self::dismiss_paste)),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{paste_preview, PREVIEW_CHARS};

    #[test]
    fn the_chip_shows_the_start_of_the_text() {
        assert_eq!(paste_preview("  a copied line \n"), "a copied line");
        let long = "é".repeat(PREVIEW_CHARS + 5);
        let preview = paste_preview(&long);
        assert_eq!(preview.chars().count(), PREVIEW_CHARS + 1);
        assert!(preview.ends_with('…'));
        assert_eq!(paste_preview(&"x".repeat(PREVIEW_CHARS)), "x".repeat(PREVIEW_CHARS));
    }
}
