//! The paste-anywhere chip (U-08): Ctrl+V with no field focused shows what the clipboard holds
//! at the foot of the window and asks "Save the clipboard to your Inbox?". Save or Enter keeps
//! it; Dismiss or Esc lets it go. Nothing is stored before that, and the window stays usable
//! around the chip.

use super::capture_box::CaptureAction;
use crate::theme::ThemeTokens;
use crate::ui::atoms::ElevationExt;
use crate::ui::components::observed;
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use crate::ui::motion::MotionExt;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;
use rust_i18n::t;
use std::sync::Arc;

const CARD_ID: &str = "paste-chip-card";
/// Lines of copied text the chip shows.
const PREVIEW_LINES: usize = 2;

/// What the chip shows of the clipboard.
#[derive(Clone)]
pub enum PastePreview {
    /// The start of the copied text.
    Text(String),
    Image(Arc<Image>),
}

/// The chip, while a paste waits for an answer.
#[derive(IntoElement)]
pub struct PasteChip {
    pub theme: ThemeTokens,
    pub preview: PastePreview,
    /// Has the keyboard while the chip is up, so Enter and Esc answer it.
    pub focus: FocusHandle,
    pub on_save: CaptureAction,
    pub on_dismiss: CaptureAction,
}

impl RenderOnce for PasteChip {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let theme = &self.theme;
        let (save, dismiss) = (self.on_save.clone(), self.on_dismiss.clone());
        let card = div()
            .id(CARD_ID)
            .track_focus(&self.focus)
            .on_key_down(answer_keys(self.on_save.clone(), self.on_dismiss.clone()))
            .w(theme.capture_box_width)
            .max_w_full()
            .flex()
            .items_center()
            .gap(theme.stack_gap)
            .px(theme.card_padding)
            .py(theme.spacing_sm)
            .rounded(theme.radius_lg)
            .border(theme.border_width_hairline)
            .border_color(theme.accent_brand_border)
            .bg(theme.bg_elevated)
            .elevation_shadow(theme)
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(Icon::new(LucideIcon::ClipboardPaste).size(theme.icon_size_md).text_color(theme.accent_brand_text))
            .child(self.words())
            .child(Button::new(dev_ids::PASTE_CHIP_DISMISS).ghost().small().label(t!("capture.paste.dismiss").to_string()).on_click(move |_, window, cx| dismiss(window, cx)))
            .child(Button::new(dev_ids::PASTE_CHIP_SAVE).primary().small().label(t!("capture.save").to_string()).on_click(move |_, window, cx| save(window, cx)));
        let chip = observed(div().id(dev_ids::PASTE_CHIP).max_w_full().child(card.slide_up(CARD_ID, theme))); // the developer API crops to the chip
        div().absolute().bottom(theme.panel_padding).left_0().right_0().px(theme.panel_padding).flex().justify_center().child(chip)
    }
}

impl PasteChip {
    /// The question, a look at the clipboard and the keys that answer.
    fn words(&self) -> Div {
        let theme = &self.theme;
        let look = match &self.preview {
            PastePreview::Text(text) => div().text_size(theme.font_size_sm).line_height(relative(theme.line_height_body)).text_color(theme.text_secondary).line_clamp(PREVIEW_LINES).text_ellipsis().child(text.clone()).into_any_element(),
            PastePreview::Image(image) => img(image.clone()).size(theme.composer_attachment_thumb_size).rounded(theme.radius_sm).into_any_element(),
        };
        let title = div().text_size(theme.font_size_sm).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(t!("capture.paste.title").to_string());
        let hint = div().text_size(theme.font_size_hint).text_color(theme.text_muted).child(t!("capture.paste.hint").to_string());
        div().flex_1().min_w_0().flex().flex_col().gap(theme.spacing_3xs).child(title).child(look).child(hint)
    }
}

/// Enter saves, Esc dismisses (no other key is taken).
fn answer_keys(save: CaptureAction, dismiss: CaptureAction) -> impl Fn(&KeyDownEvent, &mut Window, &mut App) + 'static {
    move |event, window, cx| {
        let keystroke = &event.keystroke;
        let action = match keystroke.key.as_str() {
            _ if keystroke.modifiers.modified() => return,
            "enter" => &save,
            "escape" => &dismiss,
            _ => return,
        };
        cx.stop_propagation();
        action(window, cx);
    }
}
