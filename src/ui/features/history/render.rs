//! What the history shows: "← Results" above a post opened from the Search page, and the
//! "Moved to Think" pill when going somewhere changed the workspace (U-45).

use crate::theme::ThemeTokens;
use crate::ui::atoms::ElevationExt;
use crate::ui::components::{DevId, NamedButton};
use crate::ui::dev_ids;
use crate::ui::features::command_palette::CommandId;
use crate::ui::icons::LucideIcon;
use crate::ui::keymap::{chord_text, shortcut_for};
use crate::ui::motion::{MotionExt, Speed};
use gpui_kit::component::button::Button;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;
use rust_i18n::t;

/// A click that goes somewhere.
pub type GoCallback = Box<dyn Fn(&mut Window, &mut App) + 'static>;

/// The workspace a place moved to, for its pill.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Jump {
    pub name: String,
    pub icon: LucideIcon,
    /// Tells one jump from the next, so a new one replays the entrance and outlives the old.
    pub key: u64,
}

/// "Back (Alt+←)": what a history control does, with its shortcut.
pub fn history_tooltip(command: CommandId) -> String {
    let label = crate::ui::features::command_palette::spec(command).title();
    match shortcut_for(command) {
        Some(chord) => t!("title_bar.tooltip_shortcut", label = label, keys = chord_text(chord)).to_string(),
        None => label,
    }
}

/// "← Results": back to the Search page, its words and chosen result as they were.
pub fn render_results_chip(on_back: GoCallback) -> AnyElement {
    Button::new(dev_ids::FEED_RESULTS_BACK)
        .outline()
        .small()
        .icon(Icon::new(LucideIcon::ArrowLeft))
        .label(t!("history.results").to_string())
        .named(t!("history.results_tooltip").to_string())
        .on_click(move |_, window, cx| on_back(window, cx))
        .into_any_element()
}

/// The pill under the title bar saying which workspace the window moved to.
pub fn render_jump_pill(jump: &Jump, theme: &ThemeTokens) -> AnyElement {
    let text = t!("history.moved_to", name = jump.name).to_string();
    let pill = div()
        .dev_id(dev_ids::WORKSPACE_JUMP_PILL)
        .role(Role::Status)
        .flex()
        .items_center()
        .gap(theme.inline_gap)
        .px(theme.card_padding)
        .py(theme.spacing_xs)
        .rounded(theme.radius_full)
        .bg(theme.bg_elevated)
        .border(theme.border_width_hairline)
        .border_color(theme.border)
        .elevation_shadow(theme)
        .text_size(theme.font_size_label)
        .text_color(theme.text_primary)
        .child(Icon::new(jump.icon).size(theme.icon_size_sm).text_color(theme.accent_brand))
        .child(text);
    let pill = pill.fade_in(("workspace-jump", jump.key as usize), Speed::Fast);
    div().absolute().top(theme.titlebar_height + theme.spacing_sm).left_0().right_0().flex().justify_center().child(pill).into_any_element()
}
