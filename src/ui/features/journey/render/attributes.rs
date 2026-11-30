//! The attributes: a radar on a canvas (the learning tools' six-axis radar) and each rank.

use super::super::panel::JourneyPanel;
use super::super::text::{attribute_name, tr};
use crate::domain::journey::attribute::ATTRIBUTES;
use crate::domain::journey::Attribute;
use crate::ui::features::journal::render::common::{block_title, caption, surface};
use crate::ui::features::review::learning::gaps::paint::{radar_canvas, RadarSeries};
use crate::ui::icons::LucideIcon;
use gpui_kit::*;
use rust_i18n::t;

/// The radar's outer ring is at least this rank, so a beginner's shape is small, not empty.
const MIN_OUTER_RANK: u32 = 5;

/// Ranks as shares of the radar (the strongest, or rank five, at the rim).
pub(super) fn radar_shares(ranks: &[(Attribute, u32); ATTRIBUTES]) -> [f64; ATTRIBUTES] {
    let outer = ranks.iter().map(|(_, rank)| *rank).max().unwrap_or_default().max(MIN_OUTER_RANK);
    std::array::from_fn(|i| f64::from(ranks[i].1) / f64::from(outer))
}

impl JourneyPanel {
    pub(super) fn attributes_card(&self) -> Div {
        let theme = &self.theme;
        let ranks = self.data.state.attributes.ranks();
        let series = vec![RadarSeries { colour: theme.accent_brand, scores: radar_shares(&ranks) }];
        let labels = ranks.iter().map(|(attribute, _)| attribute_name(*attribute)).collect();
        let radar = div().relative().flex_none().size(theme.journey_radar_size).mx_auto().child(radar_canvas(series, labels, theme.clone()));
        let rows = ranks.iter().map(|(attribute, rank)| self.rank_row(*attribute, *rank));
        surface(theme)
            .child(block_title(LucideIcon::Sparkles, theme.accent_brand, tr("journey.attributes.title"), theme))
            .child(radar)
            .child(div().w_full().flex().flex_wrap().gap(theme.control_gap).children(rows))
            .child(caption(tr("journey.attributes.hint"), theme))
    }

    fn rank_row(&self, attribute: Attribute, rank: u32) -> Div {
        let theme = &self.theme;
        div()
            .min_w(theme.journey_stat_width)
            .flex_1()
            .flex()
            .items_center()
            .justify_between()
            .gap(theme.inline_gap)
            .px(theme.spacing_sm)
            .py(theme.spacing_2xs)
            .rounded(theme.radius_md)
            .bg(theme.bg_elevated)
            .child(div().text_size(theme.font_size_xs).text_color(theme.text_secondary).child(attribute_name(attribute)))
            .child(div().text_size(theme.font_size_xs).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(t!("journey.attributes.rank", rank = rank).to_string()))
    }
}
