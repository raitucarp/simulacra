//! The list of publications: a card each (its template's picture, title, size and last
//! release), New publication, or a picture saying there is none yet.

use super::{send, PubCard, PublishEvent, PublishView};
use crate::theme::ThemeTokens;
use crate::ui::components::{art_state, hero_band, observed, ArtState, KeyboardStop};
use crate::ui::dev_ids;
use crate::ui::features::data::tr;
use crate::ui::icons::LucideIcon;
use crate::ui::illustration::{EmptyKey, Illustration, PublishArt};
use crate::ui::menus::{render_menu, MenuItem, MenuSection, MenuSpec, MenuText};
use crate::ui::motion::MotionExt;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::menu::ContextMenuExt;
use gpui_kit::component::Sizable;
use gpui_kit::*;
use rust_i18n::t;

fn header(view: &PublishView<'_>, theme: &ThemeTokens) -> Div {
    let art = Illustration::asset(PublishArt::Place.path(), PublishArt::KIND).width(theme.publish_card_art_width);
    let title = div().text_size(theme.font_size_xl).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(t!("publish.title").to_string());
    let count = div().text_size(theme.font_size_sm).text_color(theme.text_muted).child(crate::i18n::t_count("publish.count", view.list.len()));
    let lead = div().text_size(theme.font_size_sm).text_color(theme.text_secondary).child(t!("publish.lead").to_string());
    let new = Button::new(dev_ids::PUBLISH_NEW).primary().small().icon(LucideIcon::Plus.icon()).label(t!("publish.new").to_string()).on_click({
        let send = send(&view.on_event, PublishEvent::New);
        move |_, window, cx| send(window, cx)
    });
    let words = div().flex_1().min_w_0().flex().flex_col().gap(theme.spacing_3xs).child(div().flex().items_baseline().gap(theme.control_gap).child(title).child(count)).child(lead);
    hero_band(theme).flex().items_center().gap(theme.control_gap).child(art).child(words).child(new)
}

fn card_menu(card: &PubCard, view: &PublishView<'_>) -> MenuSpec {
    let open = MenuItem::new("publication.open", MenuText::key("publish.open")).icon(LucideIcon::BookOpen).on_click(send(&view.on_event, PublishEvent::Open(card.id.clone())));
    let delete = MenuItem::new("publication.delete", MenuText::key("publish.delete")).icon(LucideIcon::Trash).destructive().on_click(send(&view.on_event, PublishEvent::Delete(card.id.clone())));
    MenuSpec::new().section(MenuSection::new().entry(open)).section(MenuSection::new().entry(delete))
}

fn card(card: &PubCard, view: &PublishView<'_>, theme: &ThemeTokens) -> impl IntoElement {
    let art = PublishArt::of_template(card.template);
    let picture = Illustration::asset(art.path(), PublishArt::KIND).width(theme.publish_card_art_width);
    let title = div().text_size(theme.font_size_md).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).truncate().child(card.title.clone());
    let subtitle = (!card.subtitle.is_empty()).then(|| div().text_size(theme.font_size_sm).text_color(theme.text_secondary).truncate().child(card.subtitle.clone()));
    let template = tr(&format!("publish.template.{}.name", card.template.key()));
    let size = crate::i18n::t_count("publish.entries", card.entries);
    let released = card.released.as_ref().map_or_else(|| t!("publish.never_published").to_string(), |(version, when)| t!("publish.released", version = version.to_string(), when = when).to_string());
    let facts = div().text_size(theme.font_size_xs).text_color(theme.text_muted).child(format!("{template} · {size} · {released}"));
    let words = div().flex_1().min_w_0().flex().flex_col().gap(theme.spacing_3xs).child(title).children(subtitle).child(facts);
    let open = send(&view.on_event, PublishEvent::Open(card.id.clone()));
    let menu = card_menu(card, view);
    let body = div().id(dev_ids::item(dev_ids::PUBLISH_CARD, card.id.as_str())).w_full().p(theme.card_padding).rounded(theme.radius_md).bg(theme.bg_card).border(theme.border_width_hairline).border_color(theme.border_subtle).hover(|s| s.border_color(theme.accent_brand_border)).cursor_pointer().flex().items_center().gap(theme.control_gap).child(picture).child(words);
    // P15: Tab reaches the card, Enter opens it, Shift+F10 or the Menu key opens its menu.
    observed(body.pressable(theme, card.title.to_string(), std::rc::Rc::new(open))).context_menu(move |popup, window, cx| render_menu(popup, &menu, window, cx))
}

/// The list, under its header; the empty picture when there is none.
pub(super) fn render_list(view: &PublishView<'_>, theme: &ThemeTokens) -> AnyElement {
    let body = if view.list.is_empty() {
        let new = crate::ui::components::ArtAction::command(dev_ids::PUBLISH_EMPTY_NEW, crate::ui::icons::LucideIcon::Plus, t!("palette.cmd.new_publication"), crate::ui::features::command_palette::CommandId::NewPublication); // P18
        let empty = ArtState::titled(Illustration::empty(EmptyKey::NoPublications), t!("publish.empty.title").to_string(), t!("publish.empty.hint").to_string()).action(new);
        art_state(empty, theme).py(theme.section_gap)
    } else {
        let cards = view.list.iter().enumerate().map(|(n, item)| div().w_full().child(card(item, view, theme)).stagger_in(SharedString::from(format!("publication-enter-{}", item.id)), n, theme));
        div().grid().grid_cols(2).gap(theme.stack_gap).children(cards)
    };
    let column = div().w_full().max_w(theme.tasks_page_max_width).flex().flex_col().gap(theme.section_gap).child(header(view, theme)).child(body);
    div().id(dev_ids::PUBLISH_LIST).size_full().overflow_y_scroll().flex().justify_center().items_start().px(theme.panel_padding).py(theme.panel_padding).child(column).into_any_element()
}
