//! With no graph open: the bench's picture, the starter recipes as illustrated cards (and an
//! empty bench), and the saved graphs (or the empty picture while there are none).

use super::labels::tr;
use super::panel::AlchemyPanel;
use super::AlchemyEvent;
use crate::domain::alchemy::RecipeKey;
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use crate::ui::illustration::{AlchemyArt, EmptyKey, Illustration};
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::*;

impl AlchemyPanel {
    fn card(&self, id: ElementId, art: AlchemyArt, name: String, blurb: String, event: AlchemyEvent, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = &self.theme;
        let hover = theme.hover_bg;
        let picture = Illustration::asset(art.path(), AlchemyArt::KIND).width(theme.alchemy_card_width).height(theme.alchemy_card_art_height);
        div()
            .dev_id(id)
            .w(theme.alchemy_card_width)
            .p(theme.spacing_sm)
            .flex()
            .flex_col()
            .gap(theme.spacing_xs)
            .rounded(theme.radius_md)
            .bg(theme.bg_card)
            .border(theme.border_width_hairline)
            .border_color(theme.border_subtle)
            .hover(move |style| style.bg(hover))
            .cursor_pointer()
            .on_click(cx.listener(move |_, _, _, cx| cx.emit(event.clone())))
            .child(div().flex().justify_center().child(picture))
            .child(div().text_size(theme.font_size_sm).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(name))
            .child(div().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(blurb))
    }

    fn recipes(&self, cx: &mut Context<Self>) -> Div {
        let mut cards: Vec<AnyElement> = RecipeKey::ALL.iter().map(|key| {
            let art = AlchemyArt::of_recipe(key.key()).unwrap_or(AlchemyArt::Bench);
            let (name, blurb) = (tr(&format!("alchemy.recipe.{}.name", key.key())), tr(&format!("alchemy.recipe.{}.blurb", key.key())));
            self.card(dev_ids::item(dev_ids::ALCHEMY_RECIPE, key.key()), art, name, blurb, AlchemyEvent::New(Some(*key)), cx).into_any_element()
        }).collect();
        let empty = self.card(dev_ids::ALCHEMY_NEW_EMPTY.into(), AlchemyArt::Bench, tr("alchemy.gallery.empty_bench"), tr("alchemy.gallery.empty_bench_blurb"), AlchemyEvent::New(None), cx);
        cards.push(empty.into_any_element());
        div().flex().flex_wrap().gap(self.theme.spacing_md).children(cards)
    }

    fn saved(&self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        if self.choices.graphs.is_empty() {
            let art = Illustration::empty(EmptyKey::AlchemyEmpty).width(theme.art_empty_width);
            return div().flex().flex_col().items_center().gap(theme.spacing_xs).child(art).child(div().text_size(theme.font_size_xs).text_color(theme.text_muted).child(tr("alchemy.gallery.none_saved")));
        }
        let rows = self.choices.graphs.iter().map(|(id, title)| {
            let open = AlchemyEvent::Open(id.clone());
            Button::new(dev_ids::item(dev_ids::ALCHEMY_SAVED, id.as_str())).ghost().small().icon(Icon::new(LucideIcon::FlaskConical)).label(title.clone()).on_click(cx.listener(move |_, _, _, cx| cx.emit(open.clone())))
        });
        div().flex().flex_wrap().gap(theme.spacing_xs).children(rows)
    }

    fn gallery_heading(&self, key: &str) -> Div {
        div().text_size(self.theme.font_size_md).font_weight(FontWeight::SEMIBOLD).text_color(self.theme.text_primary).child(tr(key))
    }

    /// The recipes and saved graphs.
    pub(super) fn render_gallery(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = &self.theme;
        let header = div()
            .flex()
            .items_center()
            .gap(theme.spacing_md)
            .child(Illustration::asset(AlchemyArt::Bench.path(), AlchemyArt::KIND).width(theme.alchemy_card_width))
            .child(div().flex().flex_col().gap(theme.spacing_2xs).child(div().text_size(theme.font_size_lg).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(tr("alchemy.gallery.title"))).child(div().text_size(theme.font_size_sm).text_color(theme.text_secondary).child(tr("alchemy.gallery.subtitle"))));
        div()
            .dev_id(dev_ids::ALCHEMY_GALLERY)
            .size_full()
            .overflow_y_scroll()
            .p(theme.spacing_lg)
            .flex()
            .flex_col()
            .gap(theme.spacing_lg)
            .child(header)
            .child(self.gallery_heading("alchemy.gallery.recipes"))
            .child(self.recipes(cx))
            .child(self.gallery_heading("alchemy.gallery.saved"))
            .child(self.saved(cx))
    }
}
