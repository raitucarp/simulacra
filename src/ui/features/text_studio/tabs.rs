//! The compact tab strip: an icon per tab (its name as the tooltip), the open tab also named.

use super::icons::tab_icon;
use super::{send, tr, StudioEvent, StudioTab, StudioView};
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Icon, Selectable, Sizable};
use gpui_kit::*;

fn tab_button(tab: StudioTab, view: &StudioView) -> Button {
    let label = tr(&format!("studio.tab.{}", tab.key()));
    let active = view.tab == tab;
    let button = Button::new(dev_ids::item(dev_ids::STUDIO_TAB, tab.key()))
        .ghost()
        .small()
        .selected(active)
        .icon(Icon::new(tab_icon(tab)))
        .tooltip(label.clone())
        .accessibility_label(label.clone())
        .on_click(send(&view.on_event, StudioEvent::Tab(tab)));
    if active { button.label(label) } else { button }
}

/// The strip.
pub(super) fn tab_strip(view: &StudioView) -> impl IntoElement {
    let theme = &view.theme;
    div()
        .dev_id(dev_ids::STUDIO_TABS)
        .w_full()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(theme.spacing_3xs)
        .p(theme.spacing_2xs)
        .rounded(theme.radius_md)
        .bg(theme.bg_card)
        .border(theme.border_width_hairline)
        .border_color(theme.border_subtle)
        .children(StudioTab::ALL.map(|tab| tab_button(tab, view)))
}
