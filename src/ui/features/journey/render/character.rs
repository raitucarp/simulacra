//! The Character tab: who the sheet is about (class portrait, name, title, level ring and
//! experience), the attributes beside it, the rhythm of active and rest days, and the class.

use super::super::panel::JourneyPanel;
use super::super::text::{class_name, class_title, tr};
use super::card_pair;
use super::level::{level_ring, xp_bar};
use crate::ui::features::journal::render::common::{block_title, caption, count_tile, surface};
use crate::ui::icons::LucideIcon;
use crate::ui::illustration::{ClassKey, Illustration};
use crate::ui::responsive::LayoutClass;
use crate::domain::journey::JourneyClass;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use rust_i18n::t;

/// The portrait that stands for `class` (the archetype art).
pub(super) const fn portrait(class: JourneyClass) -> ClassKey {
    match class {
        JourneyClass::Scholar => ClassKey::EmpiricalScientist,
        JourneyClass::Sage => ClassKey::StoicSage,
        JourneyClass::Artisan => ClassKey::RationalistArchitect,
        JourneyClass::Orator => ClassKey::SocraticGadfly,
        JourneyClass::Explorer => ClassKey::MysticVisionary,
        JourneyClass::Gardener => ClassKey::CompassionateMentor,
    }
}

impl JourneyPanel {
    pub(super) fn render_character(&self, class: LayoutClass, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = &self.theme;
        let left = div().w_full().flex().flex_col().gap(theme.section_gap).child(self.sheet(class)).child(self.rhythm_card());
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(theme.section_gap)
            .child(card_pair(left, self.attributes_card(), theme))
            .child(self.class_card(cx))
    }

    /// Portrait, name, title, level and experience.
    fn sheet(&self, class: LayoutClass) -> Div {
        let theme = &self.theme;
        let (state, level) = (&self.data.state, self.data.state.level);
        let name = div().font_family(theme.font_family_display.clone()).text_size(theme.font_size_lg).font_weight(FontWeight::BOLD).text_color(theme.text_primary).child(self.data.name.clone());
        let title = div().text_size(theme.font_size_sm).text_color(theme.accent_brand_text).child(class_title(self.data.class, level.level));
        let who = div().flex_1().min_w_0().flex().flex_col().gap(theme.spacing_2xs).child(name).child(title).child(caption(class_name(self.data.class), theme));
        let top = div()
            .w_full()
            .flex()
            .items_center()
            .gap(theme.stack_gap)
            .when(!class.is_compact(), |row| row.child(Illustration::class(portrait(self.data.class)).width(theme.journey_portrait_width)))
            .child(div().flex_1().min_w_0().flex().flex_col().gap(theme.stack_gap).child(level_ring(level, theme)).child(who));
        let to_next = t!("journey.xp_to_next", xp = level.span - level.into, level = level.level + 1).to_string();
        let totals = t!("journey.xp_totals", total = state.xp, today = state.xp_on(self.data.today)).to_string();
        surface(theme).child(top).child(xp_bar(level, theme)).child(caption(to_next, theme)).child(caption(totals, theme))
    }

    /// Active days and rest days, worded as a rhythm.
    fn rhythm_card(&self) -> Div {
        let theme = &self.theme;
        let rhythm = self.data.state.rhythm;
        let tiles = div()
            .flex()
            .flex_wrap()
            .gap(theme.control_gap)
            .child(count_tile(rhythm.active_days.to_string(), tr("journey.rhythm.active_days"), theme.accent_brand, theme))
            .child(count_tile(rhythm.run.to_string(), tr("journey.rhythm.run"), theme.accent_success, theme))
            .child(count_tile(rhythm.longest.to_string(), tr("journey.rhythm.longest"), theme.accent_dialectic, theme))
            .child(count_tile(rhythm.rests.to_string(), tr("journey.rhythm.rests"), theme.info, theme));
        surface(theme)
            .child(block_title(LucideIcon::Moon, theme.info, tr("journey.rhythm.title"), theme))
            .child(tiles)
            .child(caption(t!("journey.rhythm.hint", days = rhythm.days_to_rest()).to_string(), theme))
    }
}
