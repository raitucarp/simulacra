//! The top of a page: where it is, its title and what it is about; and the pages before and
//! after it, at its end.

use super::figure::art;
use super::level::level_badge;
use crate::docs::{library, Page};
use crate::theme::ThemeTokens;
use crate::ui::features::docs::actions::{DocsAction, Send};
use crate::ui::features::docs::icons::docs_icon;
use crate::ui::features::docs::panel::DocsPanel;
use crate::ui::features::forge::widgets::KeyboardStop;
use crate::ui::components::hero_band;
use crate::ui::icons::LucideIcon;
use crate::ui::motion::{MotionExt, Speed};
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;
use std::rc::Rc;

const CRUMB_ID: &str = "docs-crumb";
const HEADER_ID: &str = "docs-header";
const TITLE_ID: &str = "docs-page-title";

/// One crumb: a link to the folder's page, or just its name.
fn crumb(at: usize, slug: Option<&str>, title: &str, send: &Send, theme: &ThemeTokens) -> AnyElement {
    let base = div().text_size(theme.font_size_xs).text_color(theme.text_muted);
    let Some(slug) = slug else { return base.child(title.to_string()).into_any_element() };
    let (click, key, hover) = (send.clone(), send.clone(), theme.text_primary);
    let (to, to_key) = (slug.to_string(), slug.to_string());
    let open = |slug: &str| DocsAction::Resume(slug.to_string());
    base.id((CRUMB_ID, at))
        .role(Role::Link)
        .rounded(theme.radius_xs)
        .cursor_pointer()
        .hover(move |style| style.text_color(hover))
        .keyboard_stop(theme, Rc::new(move |window, cx| key(open(&to_key), window, cx)))
        .on_click(move |_, window, cx| click(open(&to), window, cx))
        .child(title.to_string())
        .into_any_element()
}

impl DocsPanel {
    fn render_breadcrumbs(&self, slug: &str, send: &Send) -> Div {
        let theme = &self.theme;
        let home = (Some(String::new()), t!("docs.title").to_string());
        let trail = (!slug.is_empty()).then_some(home).into_iter().chain(library().breadcrumbs(slug));
        let separator = || Icon::new(LucideIcon::ChevronRight).size(theme.icon_size_xs).text_color(theme.text_muted).into_any_element();
        let crumbs = trail.enumerate().flat_map(|(at, (slug, title))| {
            let between = (at > 0).then(separator);
            between.into_iter().chain([crumb(at, slug.as_deref(), &title, send, theme)])
        });
        div().flex().flex_wrap().items_center().gap(theme.spacing_xs).children(crumbs.collect::<Vec<_>>())
    }

    /// The title, level and description of `page`.
    fn render_title(&self, page: &Page) -> Div {
        let theme = &self.theme;
        let icon = page.icon.as_deref().and_then(docs_icon).map(|icon| Icon::new(icon).flex_none().size(theme.font_size_xl).text_color(theme.accent_brand_text));
        let title = div()
            .id(TITLE_ID)
            .role(Role::Heading)
            .aria_level(1)
            .aria_label(page.title.clone())
            .min_w_0()
            .font_family(theme.font_family_display.clone())
            .text_size(theme.font_size_xl)
            .font_weight(FontWeight::BOLD)
            .text_color(theme.text_primary)
            .child(page.title.clone());
        let description = div().text_size(theme.font_size_md).line_height(relative(theme.line_height_body)).text_color(theme.text_muted).child(page.description.clone());
        let level = page.level.map(|level| div().flex().child(level_badge(level, theme)));
        let row = div().flex().items_center().gap(theme.spacing_sm).children(icon).child(title);
        div().flex_1().min_w_0().flex().flex_col().gap(theme.spacing_sm).children(level).child(row).child(description)
    }

    /// `compact`: little room, the picture is left out.
    pub(super) fn render_header(&self, page: &Page, compact: bool, send: &Send) -> Div {
        let theme = &self.theme;
        let picture = page.illustration.as_deref().filter(|_| !compact).map(|key| art(key, theme.docs_art_height));
        let band = hero_band(theme).flex().items_center().gap(theme.spacing_lg).child(self.render_title(page)).children(picture);
        div()
            .flex()
            .flex_col()
            .gap(theme.spacing_sm)
            .py(theme.spacing_xl)
            .child(self.render_breadcrumbs(&page.slug, send))
            .child(band.fade_in(SharedString::from(format!("{HEADER_ID}-{}", page.slug)), Speed::Base))
    }
}
