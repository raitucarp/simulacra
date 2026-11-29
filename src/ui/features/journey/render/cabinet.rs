//! The Cabinet tab: trophies and badges. What is not earned yet shows as a faint silhouette
//! with how it is earned and how far the user is.

use super::super::panel::JourneyPanel;
use super::super::text::{award_name, badge_hint, progress_text, tr, trophy_hint};
use crate::domain::journey::badges::BADGES;
use crate::domain::journey::{Award, Trophy};
use crate::theme::Gradient;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::features::day_filter::format_day;
use crate::ui::features::journal::render::common::{block_title, caption, surface};
use crate::ui::components::progress_line;
use crate::ui::icons::LucideIcon;
use crate::ui::illustration::{Illustration, JourneyArt};
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use rust_i18n::t;

impl JourneyPanel {
    pub(super) fn render_cabinet(&self) -> impl IntoElement {
        let theme = &self.theme;
        let trophies: Vec<Award> = Trophy::ALL.iter().map(|trophy| Award::Trophy(*trophy)).collect();
        let badges: Vec<Award> = BADGES.iter().map(|badge| Award::Badge(*badge)).collect();
        div()
            .dev_id(dev_ids::JOURNEY_CABINET)
            .w_full()
            .flex()
            .flex_col()
            .gap(theme.section_gap)
            .child(self.shelf(LucideIcon::Trophy, "journey.cabinet.trophies", trophies))
            .child(self.shelf(LucideIcon::Shield, "journey.cabinet.badges", badges))
    }

    /// One shelf, its earned pieces first.
    fn shelf(&self, icon: LucideIcon, title: &str, awards: Vec<Award>) -> Div {
        let theme = &self.theme;
        let earned = awards.iter().filter(|award| self.data.awards.has(**award)).count();
        let count = t!("journey.cabinet.earned", count = earned, total = awards.len()).to_string();
        let mut sorted = awards;
        sorted.sort_by_key(|award| !self.data.awards.has(*award));
        let tiles = sorted.into_iter().map(|award| self.award_tile(award));
        surface(theme)
            .child(div().w_full().flex().justify_between().child(block_title(icon, theme.warning, tr(title), theme)).child(caption(count, theme)))
            .child(div().w_full().flex().flex_wrap().justify_center().gap(theme.control_gap).children(tiles))
    }

    /// Count reached and needed, and how the award is earned.
    fn award_facts(&self, award: Award) -> (u32, u32, String) {
        match award {
            Award::Badge(badge) => (badge.progress(&self.data.state.tally), badge.goal, badge_hint(badge)),
            Award::Trophy(trophy) => (trophy.measure(&self.data.state, &self.data.quests).min(trophy.goal()), trophy.goal(), trophy_hint(trophy)),
        }
    }

    fn award_tile(&self, award: Award) -> Div {
        let theme = &self.theme;
        let (done, goal, hint) = self.award_facts(award);
        let earned = self.data.awards.earned_at(award);
        let (tile, size) = match award {
            Award::Badge(_) => (theme.journey_badge_tile, theme.journey_badge_art),
            Award::Trophy(_) => (theme.journey_trophy_tile, theme.journey_trophy_art),
        };
        let art = div().when(earned.is_none(), |art| art.opacity(theme.journey_locked_opacity)).child(Illustration::journey(JourneyArt::from(award)).width(size));
        let foot = match earned {
            Some(at) => caption(t!("journey.cabinet.earned_on", date = format_day(crate::time::local_date(at))).to_string(), theme).text_center(),
            None => div().w_full().flex().flex_col().gap(theme.spacing_2xs).child(progress_line(format!("journey-award-{}", award.id()), done as f32 / goal.max(1) as f32, Gradient::Journey, theme)).child(caption(progress_text(done, goal), theme).text_center()),
        };
        div()
            .flex_none()
            .w(tile)
            .flex()
            .flex_col()
            .items_center()
            .gap(theme.spacing_2xs)
            .p(theme.spacing_sm)
            .rounded(theme.radius_md)
            .border(theme.border_width_hairline)
            .border_color(theme.border_subtle)
            .child(art)
            .child(div().text_size(theme.font_size_xs).font_weight(FontWeight::SEMIBOLD).text_center().text_color(if earned.is_some() { theme.text_primary } else { theme.text_secondary }).child(award_name(award)))
            .child(caption(hint, theme).text_center())
            .child(div().flex_1())
            .child(foot)
    }
}
