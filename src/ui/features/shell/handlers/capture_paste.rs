//! Paste anywhere (U-08): Ctrl+V with no field focused. Copied files open the import sheet as
//! before; copied text or an image is shown first and saved to the Inbox only once the user
//! says so. A stray paste used to store whatever was on the clipboard, a password included,
//! as a searchable post at once.

use super::super::view::AppView;
use gpui_kit::component::WindowExt;
use gpui_kit::*;
use rust_i18n::t;

/// Characters of copied text the question shows.
const PREVIEW_CHARS: usize = 160;

/// What the clipboard held, waiting for the answer.
#[derive(Clone)]
enum Pasted {
    Text(String),
    Image(Image),
}

/// The start of `text` as the question shows it: trimmed, cut at [`PREVIEW_CHARS`] with "…".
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
            ClipboardEntry::Image(image) => self.confirm_paste(t!("capture.paste.image").to_string(), Pasted::Image(image), window, cx),
            ClipboardEntry::String(text) if crate::state::AppState::is_capturable(text.text()) => {
                self.confirm_paste(paste_preview(text.text()), Pasted::Text(text.text().to_string()), window, cx);
            }
            ClipboardEntry::String(_) => {}
        }
    }

    /// Asks "Save the clipboard to your Inbox?" under a look at what it holds.
    fn confirm_paste(&mut self, preview: String, pasted: Pasted, window: &mut Window, cx: &mut Context<Self>) {
        let view = cx.entity().downgrade();
        window.open_alert_dialog(cx, move |alert, _, _| {
            let (view, pasted) = (view.clone(), pasted.clone());
            alert
                .confirm()
                .title(t!("capture.paste.title").to_string())
                .description(preview.clone())
                .ok_text(t!("capture.save").to_string())
                .cancel_text(t!("composer.cancel").to_string())
                .on_ok(move |_, window, cx| {
                    let pasted = pasted.clone();
                    let _ = view.update(cx, |this, cx| this.save_pasted(pasted, window, cx));
                    true
                })
        });
    }

    fn save_pasted(&mut self, pasted: Pasted, window: &mut Window, cx: &mut Context<Self>) {
        match pasted {
            Pasted::Image(image) => self.capture_image(&image, window, cx),
            Pasted::Text(text) => {
                self.capture_text(&text, window, cx);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{paste_preview, PREVIEW_CHARS};

    #[test]
    fn the_question_shows_the_start_of_the_text() {
        assert_eq!(paste_preview("  a copied line \n"), "a copied line");
        let long = "é".repeat(PREVIEW_CHARS + 5);
        let preview = paste_preview(&long);
        assert_eq!(preview.chars().count(), PREVIEW_CHARS + 1);
        assert!(preview.ends_with('…'));
        assert_eq!(paste_preview(&"x".repeat(PREVIEW_CHARS)), "x".repeat(PREVIEW_CHARS));
    }
}
