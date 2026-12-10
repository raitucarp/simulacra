//! Before there is anything to show: with no canvas open, the illustrated invitation with
//! the starter boards (and the canvases already made) as picture cards; on an empty canvas,
//! a short hint in the middle of the board.

use super::events::CanvasEvent;
use super::panel::CanvasPanel;
use crate::domain::canvas::Template;
use crate::ui::components::{art_note, art_state, Activate, ArtState, DevId, KeyboardStop};
use crate::ui::dev_ids;
use crate::ui::features::data::tr;
use crate::ui::illustration::{CanvasArt, EmptyKey, GuideKey, Illustration};
use gpui_kit::*;
use rust_i18n::t;

impl CanvasPanel {
    /// One picture card that sends `event`.
    fn start_card(&self, key: &str, art: Illustration, name: String, event: CanvasEvent, cx: &mut Context<Self>) -> Stateful<Div> {
        let theme = &self.theme;
        let entity = cx.entity().downgrade();
        let press: Activate = std::rc::Rc::new(move |_, cx| {
            let _ = entity.update(cx, |_, cx| cx.emit(event.clone()));
        });
        div()
            .id(dev_ids::item(dev_ids::CANVAS_TEMPLATE, key))
            .w(theme.canvas_template_card_width)
            .p(theme.spacing_sm)
            .flex()
            .flex_col()
            .items_center()
            .gap(theme.spacing_xs)
            .rounded(theme.radius_lg)
            .bg(theme.bg_card)
            .border(theme.border_width_hairline)
            .border_color(theme.border)
            .cursor_pointer()
            .hover(|d| d.border_color(theme.accent_brand))
            .child(art.height(theme.canvas_template_art_height))
            .pressable(theme, name.clone(), press)
            .child(div().text_size(theme.font_size_sm).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(name))
    }

    /// The starter boards, a blank canvas, then the canvases already made.
    fn start_cards(&self, cx: &mut Context<Self>) -> Div {
        let blank = self.start_card("blank", Illustration::scene(GuideKey::Canvas), t!("canvas.new.blank").to_string(), CanvasEvent::New(None), cx);
        let starters: Vec<_> = Template::ALL.iter().map(|&template| {
            let art = Illustration::asset(CanvasArt::of(template).path(), CanvasArt::KIND);
            self.start_card(template.key(), art, tr(&template.text_key("name")), CanvasEvent::New(Some(template)), cx)
        }).collect();
        let made: Vec<_> = self.data.canvases.iter().take(6).map(|(id, name)| self.start_card(id.as_str(), Illustration::scene(GuideKey::Canvas), name.to_string(), CanvasEvent::Switch(id.clone()), cx)).collect();
        let theme = &self.theme;
        let row = |cards: Vec<Stateful<Div>>| div().flex().flex_wrap().justify_center().gap(theme.control_gap).children(cards);
        let made_title = (!made.is_empty()).then(|| div().text_size(theme.font_size_sm).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_muted).child(t!("canvas.menu.recent").to_string()));
        let mut cards = vec![blank];
        cards.extend(starters);
        div().flex().flex_col().items_center().gap(theme.stack_gap).child(row(cards)).children(made_title).child(row(made))
    }

    /// The screen with no canvas open.
    pub(super) fn render_start(&self, cx: &mut Context<Self>) -> AnyElement {
        let theme = &self.theme;
        let art = Illustration::empty(EmptyKey::CanvasEmpty).width(theme.art_empty_width);
        let invite = art_state(ArtState::titled(art, t!("canvas.empty.title").to_string(), t!("canvas.empty.hint").to_string()), theme);
        div()
            .dev_id(dev_ids::CANVAS_EMPTY)
            .size_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .items_center()
            .gap(theme.section_gap)
            .p(theme.panel_padding)
            .child(invite)
            .child(self.start_cards(cx))
            .into_any_element()
    }

    /// The hint over an open canvas with nothing on it yet.
    pub(super) fn render_blank_hint(&self) -> Option<AnyElement> {
        let empty = self.spec().is_some_and(|spec| spec.items.is_empty() && spec.groups.is_empty());
        let theme = &self.theme;
        empty.then(|| {
            let note = art_note(Illustration::scene(GuideKey::CanvasShelf).width(theme.art_spot_width), t!("canvas.blank.hint").to_string(), theme);
            div().absolute().size_full().flex().items_center().justify_center().child(note).into_any_element()
        })
    }
}
