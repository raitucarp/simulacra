//! The illustrated empty state when the current roster has nobody in it: create one in the
//! Forge or, for agents, describe one in words.

use super::pane::create_label;
use super::params::LabMode;
use crate::theme::ThemeTokens;
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use crate::ui::illustration::{EmptyKey, Illustration};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::*;
use rust_i18n::t;
use std::rc::Rc;

const CREATE_ID: &str = "roster-empty-create";

type Action = Rc<dyn Fn(&mut Window, &mut App)>;

/// The empty roster; `(on_create, on_describe)` open the Forge and Agent from a description.
pub(super) fn render_empty_roster(mode: LabMode, theme: &ThemeTokens, (on_create, on_describe): (Action, Action)) -> Div {
    let title = match mode {
        LabMode::NetworkAgents => t!("lab.empty_agents"),
        LabMode::PersonaLab => t!("lab.empty_personas"),
    };
    let create = Button::new(CREATE_ID).primary().icon(LucideIcon::Plus).label(create_label(mode)).on_click(move |_, w, cx| on_create(w, cx));
    let describe = (mode == LabMode::NetworkAgents).then(|| {
        Button::new(dev_ids::ROSTER_EMPTY_DESCRIBE).outline().icon(LucideIcon::WandSparkles).label(t!("conjure.empty_roster").to_string()).on_click(move |_, w, cx| on_describe(w, cx))
    });
    div()
        .flex_1()
        .h_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(theme.spacing_md)
        .child(crate::ui::components::art_backdrop(Illustration::empty(EmptyKey::NoAgents).width(theme.forge_empty_art_width), theme))
        .child(div().text_size(theme.font_size_lg).font_weight(FontWeight::SEMIBOLD).child(title.to_string()))
        .child(div().text_size(theme.font_size_sm).text_color(theme.text_muted).child(t!("lab.empty_hint").to_string()))
        .child(div().flex().flex_wrap().justify_center().gap(theme.control_gap).child(create).children(describe))
        .child(crate::ui::features::docs::learn_more(crate::docs::LearnTopic::Agents, theme))
}
