//! Clipboard sharing of a thought: permalink, share text and the share button.

use super::super::consts::SHARE_BTN_ID_PREFIX;
use crate::domain::{Post, Profile};
use crate::theme::ThemeTokens;
use crate::ui::components::{tipped_icon_button, FocusTip};
use crate::ui::icons::LucideIcon;
use gpui_kit::component::notification::Notification;
use gpui_kit::{App, ClipboardItem, Styled, Window};
use rust_i18n::t;

/// Blank line separating the thought from its attribution.
const SHARE_PARAGRAPH_BREAK: &str = "\n\n";
/// Leading dash of the attribution line.
const SHARE_ATTRIBUTION_DASH: &str = "— ";
/// Line break before the permalink.
const SHARE_LINE_BREAK: &str = "\n";

/// Notification id so repeated copies replace the previous toast.
struct ClipboardNotice;

/// Stable local permalink of a thought: `simulacra://<network>/post/<id>`.
pub fn post_permalink(post: &Post) -> String {
    crate::domain::post::distill::post_link(post.network_id.as_str(), post.id.as_str())
}

/// Shareable text: the thought, an attribution line and its permalink.
pub fn share_text(post: &Post, author: &Profile) -> String {
    format!(
        "{}{SHARE_PARAGRAPH_BREAK}{SHARE_ATTRIBUTION_DASH}{} {}{SHARE_LINE_BREAK}{}",
        post.content.trim(),
        author.name,
        author.handle,
        post_permalink(post)
    )
}

/// Writes `text` to the system clipboard and confirms with a toast.
pub(crate) fn copy_with_toast(text: String, toast: String, window: &mut Window, cx: &mut App) {
    cx.write_to_clipboard(ClipboardItem::new_string(text));
    crate::ui::feedback::show(crate::domain::preferences::ToastKind::Confirmation, Notification::success(toast).id::<ClipboardNotice>(), window, cx);
}

/// Share icon: copies the share text (thought, author, permalink) to the clipboard. Named, 24 px
/// and a tab stop like the rest of the action row.
pub(crate) fn render_share_button(post: &Post, author: &Profile, theme: &ThemeTokens) -> FocusTip {
    let text = share_text(post, author);
    let muted = theme.text_muted;
    tipped_icon_button(format!("{SHARE_BTN_ID_PREFIX}{}", post.id), LucideIcon::Share2, t!("a11y.share").to_string(), move |button| {
        button.text_color(muted).on_click(move |_, window, cx| copy_with_toast(text.clone(), t!("post.shared").to_string(), window, cx))
    })
}
