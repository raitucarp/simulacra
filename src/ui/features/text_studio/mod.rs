//! The Text studio: a properties panel for the text of a post, its tabs laid out as a compact
//! icon strip. Modifiers (a live, non-destructive stack of `domain::text_ops` operators),
//! Material, Lighting, Camera, World and Overlays. It opens on the right of the shell: beside
//! the post editor (reading the edited text live) or on any post from "…" ▸ Edit & history ▸
//! Text studio. [`render_text_studio`] draws it from a [`StudioView`], so another host (the
//! Shape workspace) can embed the same panel.

mod add_menu;
mod art;
mod diff;
mod guide;
mod icons;
mod lenses;
mod menu;
mod modifier_card;
mod modifiers;
mod panel;
mod params;
mod place;
mod readings;
mod tabs;
mod tinted;
mod world;
#[cfg(test)]
mod tests;

pub use art::{family_art, picture, tab_art};
pub use icons::{family_icon, op_icon, tab_icon};
pub use menu::studio_submenu;
pub use panel::render_text_studio;
pub use place::{render_studio_place, PlaceView};

use crate::domain::text_ops::lens::lighting::Lighting;
use crate::domain::text_ops::lens::overlays::Overlay;
use crate::domain::text_ops::lens::world::WorldKind;
use crate::domain::text_ops::{ParamValue, StackRun, TextStudio};
use crate::domain::PostId;
use crate::theme::ThemeTokens;
use crate::ui::features::data::{DataAction, DataEvent};
use gpui_kit::component::input::InputState;
use gpui_kit::{App, ClickEvent, Entity, Window};

/// A tab of the panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum StudioTab {
    #[default]
    Modifiers,
    Material,
    Lighting,
    Camera,
    World,
    Overlays,
}

impl StudioTab {
    pub const ALL: [Self; 6] = [Self::Modifiers, Self::Material, Self::Lighting, Self::Camera, Self::World, Self::Overlays];

    /// Stable key (locale keys `studio.tab.<key>`, element ids, menu ids).
    pub const fn key(self) -> &'static str {
        match self {
            Self::Modifiers => "modifiers",
            Self::Material => "material",
            Self::Lighting => "lighting",
            Self::Camera => "camera",
            Self::World => "world",
            Self::Overlays => "overlays",
        }
    }
}

/// One interaction with the studio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StudioEvent {
    /// Opens the studio on a post at a tab.
    Open(PostId, StudioTab),
    Close,
    Tab(StudioTab),
    /// Adds an operator (by key) to the bottom of the stack, with these values over its defaults.
    Add(&'static str, Vec<(&'static str, ParamValue)>),
    Remove(u32),
    Move(u32, isize),
    Toggle(u32),
    Fold(u32),
    SetParam(u32, &'static str, ParamValue),
    /// Asks an agent for an AI modifier's answer.
    Run(u32),
    /// Bakes the stack down to this modifier into the text; `None` bakes all of it.
    Apply(Option<u32>),
    Lighting(Lighting),
    Overlay(Overlay),
    WorldKind(WorldKind),
    WorldAdd,
    WorldRemove(WorldKind, String),
    WorldHold(String),
    DismissGuide,
}

/// Everything the panel shows, read once per frame.
pub struct StudioView {
    pub post_id: PostId,
    pub tab: StudioTab,
    /// The text the stack starts from: the editor's text while editing, else the post's.
    pub source: String,
    pub studio: TextStudio,
    pub run: StackRun,
    pub lighting: Lighting,
    pub overlay: Overlay,
    pub world_kind: WorldKind,
    pub world_input: Option<Entity<InputState>>,
    /// Modifiers whose agent run is in flight.
    pub running: Vec<u32>,
    pub problem: Option<String>,
    /// Agents that may write the persona voice: (id, name).
    pub agents: Vec<(String, String)>,
    /// Open beside the editor: "Apply" writes into it.
    pub from_editor: bool,
    /// An agent's post: "Apply" makes a new post that quotes it.
    pub agent_post: bool,
    pub guide_open: bool,
    pub on_event: DataAction,
    pub theme: ThemeTokens,
}

/// A click handler sending `event`.
pub(crate) fn send(on_event: &DataAction, event: StudioEvent) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    let on_event = on_event.clone();
    move |_, window, cx| on_event(DataEvent::TextStudio(event.clone()), window, cx)
}

/// Translated text of `key`.
pub(crate) fn tr(key: &str) -> String {
    crate::ui::features::data::tr(key)
}
