//! The header: the atlas art, the title with level and class title, the privacy note, and
//! the tabs.

use super::super::panel::JourneyPanel;
use super::super::tab::JourneyTab;
use super::super::text::{class_title, tr};
use crate::ui::components::{hero_band, observed, segment_pill, segmented_track, Segment};
use crate::ui::dev_ids;
use crate::ui::features::journal::render::common::caption;
use crate::ui::icons::LucideIcon;
use crate::ui::illustration::{Illustration, SpotKey};
use crate::ui::responsive::LayoutClass;
use gpui_kit::component::Icon;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use rust_i18n::t;

impl JourneyPanel {
    pub(super) fn render_header(&self, class: LayoutClass, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = &self.theme;
        let level = self.data.state.level.level;
        let subtitle = t!("journey.subtitle", level = level, title = class_title(self.data.class, level)).to_string();
        let titles = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(theme.spacing_3xs)
            .child(div().font_family(theme.font_family_display.clone()).text_size(theme.font_size_xl).font_weight(FontWeight::BOLD).text_color(theme.text_primary).child(tr("journey.title")))
            .child(div().text_size(theme.font_size_xs).text_color(theme.text_muted).child(subtitle))
            .child(self.privacy_note());
        let art = Illustration::spot(SpotKey::Atlas).width(theme.art_spot_width);
        div()
            .flex()
            .flex_col()
            .gap(theme.stack_gap)
            .child(hero_band(theme).flex().items_center().gap(theme.section_gap).when(!class.is_compact(), |row| row.child(art)).child(titles))
            .child(self.render_tabs(class, cx))
    }

    fn privacy_note(&self) -> Div {
        let theme = &self.theme;
        div()
            .w_full()
            .flex()
            .items_start()
            .gap(theme.inline_gap)
            .child(Icon::new(LucideIcon::Lock).size(theme.icon_size_xs).text_color(theme.accent_success_text))
            .child(caption(tr("journey.privacy_note"), theme).flex_1().min_w_0())
    }

    fn render_tabs(&self, class: LayoutClass, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = &self.theme;
        let pills = JourneyTab::ALL.into_iter().map(|tab| {
            let label = if class.is_compact() { String::new() } else { tr(&tab.label_key()) };
            let segment = Segment { id: dev_ids::item(dev_ids::JOURNEY_TAB, tab.key()), icon: tab.icon(), label, active: self.tab == tab, active_icon_color: theme.accent_brand };
            let entity = cx.entity().downgrade();
            observed(segment_pill(segment, theme, move |_, cx| {
                let _ = entity.update(cx, |panel, cx| panel.show(tab, cx));
            }))
        });
        segmented_track(theme).children(pills)
    }
}
