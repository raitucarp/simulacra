//! Settings › About: the app and its version, who makes it, and how to support it. Every link
//! opens in the browser.

use super::common::{card, muted_note, section, section_label};
use crate::theme::{Gradient, ThemeTokens};
use crate::ui::components::DevId;
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::button::{Button, ButtonVariants};
use gpui_kit::component::Sizable;
use gpui_kit::*;
use rust_i18n::t;

/// The app's name (never translated) and the version in use.
const APP_NAME: &str = "Simulacra";
const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Where the guide and the source code are.
const GUIDE_URL: &str = "https://simulacra.raitucarp.name";
const SOURCE_URL: &str = "https://github.com/raitucarp/simulacra";
/// The maker, their website and their Ko-fi page.
const MAKER: &str = "@raitucarp";
const MAKER_URL: &str = "https://github.com/raitucarp";
const WEBSITE: &str = "raitucarp.name";
const WEBSITE_URL: &str = "https://raitucarp.name";
const KOFI_URL: &str = "https://ko-fi.com/raitucarp";

/// The whole About pane.
pub fn render_about(theme: &ThemeTokens) -> impl IntoElement {
    div().flex().flex_col().gap(theme.section_gap).child(app(theme)).child(maker(theme)).child(support(theme)).dev_id(dev_ids::SETTINGS_ABOUT)
}

/// A quiet button opening `url` in the browser (the address shows as its tooltip).
fn link(id: &'static str, icon: LucideIcon, label: impl Into<SharedString>, url: &'static str) -> Button {
    Button::new(id).outline().small().icon(icon).label(label).tooltip(url).on_click(move |_, _, cx| cx.open_url(url))
}

/// Buttons side by side, wrapping on narrow windows.
fn links(theme: &ThemeTokens) -> Div {
    div().flex().flex_wrap().items_center().gap(theme.spacing_sm)
}

/// SUPPORT SIMULACRA: a thank-you note and the Ko-fi button.
fn support(theme: &ThemeTokens) -> Div {
    let kofi = Button::new(dev_ids::ABOUT_SUPPORT_KOFI)
        .primary()
        .icon(LucideIcon::Heart)
        .label(t!("about.support.button").to_string())
        .tooltip(KOFI_URL)
        .on_click(|_, _, cx| cx.open_url(KOFI_URL));
    let note = div().min_w_0().text_size(theme.font_size_sm).text_color(theme.text_secondary).child(t!("about.support.note").to_string());
    let body = card(theme).gap(theme.spacing_md).bg(theme.gradient(Gradient::Hero)).child(note).child(links(theme).child(kofi));
    section(section_label(theme, t!("about.support.title")), body, theme)
}

/// THE APP: the name and version, and the guide and source code.
fn app(theme: &ThemeTokens) -> Div {
    let name = div().text_size(theme.font_size_lg).font_weight(FontWeight::BOLD).text_color(theme.text_primary).child(APP_NAME);
    let heading = div().flex().flex_col().gap(theme.spacing_2xs).child(name).child(muted_note(theme, t!("about.app.version", version = VERSION)));
    let buttons = links(theme)
        .child(link(dev_ids::ABOUT_GUIDE_LINK, LucideIcon::BookOpen, t!("about.app.guide").to_string(), GUIDE_URL))
        .child(link(dev_ids::ABOUT_SOURCE_LINK, LucideIcon::Code, t!("about.app.source").to_string(), SOURCE_URL));
    let body = card(theme).gap(theme.spacing_sm).child(heading).child(muted_note(theme, t!("about.app.note"))).child(buttons);
    section(section_label(theme, t!("about.app.title")), body, theme)
}

/// MADE BY: the maker on GitHub and their website.
fn maker(theme: &ThemeTokens) -> Div {
    let buttons = links(theme)
        .child(link(dev_ids::ABOUT_MAKER_LINK, LucideIcon::User, MAKER, MAKER_URL))
        .child(link(dev_ids::ABOUT_WEBSITE_LINK, LucideIcon::Globe, WEBSITE, WEBSITE_URL));
    let body = card(theme).gap(theme.spacing_sm).child(muted_note(theme, t!("about.maker.note"))).child(buttons);
    section(section_label(theme, t!("about.maker.title")), body, theme)
}
