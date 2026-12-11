//! The panel's frame: docked on the right, a header (title, what it works on, the cross), the
//! tab strip, the scrolling body of the open tab, and the Modifiers tab's footer.

use crate::ui::components::NamedButton;
use super::tabs::tab_strip;
use super::{lenses, modifiers, readings, send, tr, world, StudioEvent, StudioTab, StudioView};
use crate::ui::atoms::ElevationExt;
use crate::ui::components::observed;
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;

/// Where the studio works: beside the editor, on the user's post, or on an agent's.
fn subtitle_key(view: &StudioView) -> &'static str {
    match (view.from_editor, view.agent_post) {
        (true, _) => "studio.on_editor",
        (false, true) => "studio.on_agent_post",
        (false, false) => "studio.on_post",
    }
}

fn header(view: &StudioView) -> Div {
    let theme = &view.theme;
    let title = div().font_family(theme.font_family_display.clone()).text_size(theme.font_size_md).font_weight(FontWeight::BOLD).text_color(theme.text_primary).child(tr("studio.title"));
    let subtitle = div().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(tr(subtitle_key(view)));
    let close = Button::new(dev_ids::STUDIO_CLOSE).ghost().xsmall().icon(Icon::new(LucideIcon::X)).named(tr("studio.close")).on_click(send(&view.on_event, StudioEvent::Close));
    let icon = div().flex_none().text_color(theme.accent_brand_text).child(Icon::new(LucideIcon::Sliders).size(theme.icon_size_lg));
    let titles = div().flex_1().min_w_0().flex().flex_col().child(title).child(subtitle);
    div().w_full().flex().items_center().gap(theme.control_gap).child(icon).child(titles).child(close)
}

/// The open tab's content.
fn body(view: &StudioView) -> AnyElement {
    match view.tab {
        StudioTab::Modifiers => modifiers::modifiers_tab(view).into_any_element(),
        StudioTab::Material => readings::material_tab(view).into_any_element(),
        StudioTab::Camera => readings::camera_tab(view).into_any_element(),
        StudioTab::Lighting => lenses::lighting_tab(view).into_any_element(),
        StudioTab::Overlays => lenses::overlays_tab(view).into_any_element(),
        StudioTab::World => world::world_tab(view).into_any_element(),
    }
}

/// The panel, docked on the right edge of its parent.
pub fn render_text_studio(view: &StudioView) -> impl IntoElement {
    let theme = &view.theme;
    let problem = view.problem.clone().map(|text| div().text_size(theme.font_size_xs).text_color(theme.accent_danger_text).child(text));
    let scroll = div().id(dev_ids::STUDIO_SCROLL).flex_1().min_h_0().overflow_y_scroll().flex().flex_col().gap(theme.stack_gap).children(problem).child(body(view));
    let panel = div()
        .id(dev_ids::STUDIO)
        .absolute()
        .top_0()
        .right_0()
        .bottom_0()
        .w(theme.text_studio_width)
        .occlude()
        .p(theme.panel_padding)
        .bg(theme.bg_elevated)
        .border_l(theme.border_width_hairline)
        .border_color(theme.border)
        .elevation_shadow(theme)
        .flex()
        .flex_col()
        .gap(theme.stack_gap)
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(header(view))
        .child(tab_strip(view))
        .child(scroll)
        .children((view.tab == StudioTab::Modifiers).then(|| modifiers::footer(view)));
    observed(panel)
}
