//! Who the user writes as (U-60): every persona of the open network with the current one
//! ticked, then "Manage personas…" (the Persona Lab). The same menu opens from the sidebar's
//! identity card, the rail's avatar and the composer's identity chip; picking one switches
//! persona and says so in a toast.

use crate::domain::{Profile, ProfileId};
use crate::theme::ThemeTokens;
use crate::ui::atoms::render_profile_avatar;
use crate::ui::icons::LucideIcon;
use crate::ui::menus::{render_menu, MenuItem, MenuSection, MenuSpec, MenuText};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::menu::DropdownMenu;
use gpui_kit::{Anchor, App, IntoElement, Window};
use std::rc::Rc;

/// What was picked in the menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PersonaPick {
    /// Write as this persona from now on.
    WriteAs(ProfileId),
    /// Open the Persona Lab.
    Manage,
}

pub type PersonaCallback = Rc<dyn Fn(PersonaPick, &mut Window, &mut App) + 'static>;

/// The personas the menu lists and the one written as now.
#[derive(Clone)]
pub struct PersonaChoices {
    pub personas: Vec<Profile>,
    pub active: Option<ProfileId>,
    pub on_pick: PersonaCallback,
}

/// The persona menu: `active` ticked, each persona with its handle.
pub fn persona_menu_spec(personas: &[Profile], active: Option<&ProfileId>, on_pick: &PersonaCallback) -> MenuSpec {
    let items = personas.iter().map(|persona| {
        let (on_pick, id) = (on_pick.clone(), persona.id.clone());
        MenuItem::new("persona.write_as", MenuText::plain(persona.name.clone()))
            .detail(MenuText::plain(persona.display_handle()))
            .checked(Some(&persona.id) == active)
            .on_click(move |window, cx| on_pick(PersonaPick::WriteAs(id.clone()), window, cx))
    });
    let on_manage = on_pick.clone();
    let manage = MenuItem::new("persona.manage", MenuText::key("persona.manage")).icon(LucideIcon::Users).on_click(move |window, cx| on_manage(PersonaPick::Manage, window, cx));
    MenuSpec::new().section(MenuSection::labelled("persona.write_as").entries(items)).section(MenuSection::new().entry(manage)).scrollable()
}

/// `trigger` opening the persona menu from its `anchor` corner.
pub fn with_persona_menu(trigger: Button, anchor: Anchor, choices: &PersonaChoices) -> impl IntoElement {
    let PersonaChoices { personas, active, on_pick } = choices.clone();
    trigger.dropdown_menu_with_anchor(anchor, move |menu, window, cx| render_menu(menu, &persona_menu_spec(&personas, active.as_ref(), &on_pick), window, cx))
}

/// A ghost button showing `profile`'s avatar (and its name unless `compact`), named "Writing
/// as …" for screen readers; it opens the persona menu.
pub fn identity_button(id: &'static str, profile: Option<&Profile>, compact: bool, theme: &ThemeTokens) -> Button {
    use gpui_kit::component::Sizable;
    use gpui_kit::{div, ParentElement, Styled};
    let name = profile.map(|p| p.name.clone()).unwrap_or_default();
    let label = rust_i18n::t!("persona.writing_as", name = name.as_str()).to_string();
    let button = Button::new(id).ghost().small().tooltip(label.clone()).accessibility_label(label);
    let button = match profile {
        Some(profile) => button.child(render_profile_avatar(profile, theme.avatar_size_sm, theme)),
        None => button.icon(gpui_kit::component::Icon::new(LucideIcon::Users)),
    };
    if compact { button } else { button.child(div().min_w_0().truncate().text_size(theme.font_size_xs).child(name)).dropdown_caret(true) }
}

impl PersonaChoices {
    /// The personas of the open network in `state`, the current one ticked.
    pub fn of(state: &crate::state::AppState, on_pick: PersonaCallback) -> Self {
        let personas = state.current_network_personas().into_iter().cloned().collect();
        Self { personas, active: Some(state.active_profile_id.clone()), on_pick }
    }
}
