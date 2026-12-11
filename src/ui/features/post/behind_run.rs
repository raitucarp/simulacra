//! U-17: the run behind a post in "Behind this post": who wrote it (an agent, labelled as AI),
//! on which provider and model, what it was asked, when, and where the text lives and was sent;
//! then "Ask <agent> again" on an agent's post that can be asked again.

use super::made_text::{asked_text, model_text, where_text, writer_text, NameOf};
use crate::domain::{Post, Profile};
use crate::theme::ThemeTokens;
use crate::ui::components::Activate;
use crate::ui::dev_ids;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::button::Button;
use gpui_kit::component::{Icon, Sizable};
use gpui_kit::{div, Div, FontWeight, IntoElement, ParentElement, Styled};
use rust_i18n::t;

/// What the card shows for one post.
pub(crate) struct BehindPost<'a> {
    pub post: &'a Post,
    pub author: &'a Profile,
    /// Names the agent a record names.
    pub name_of: NameOf<'a>,
    /// Asks the post's agent again (`None`: it cannot be asked again here).
    pub ask_again: Option<Activate>,
}

impl BehindPost<'_> {
    /// Whether AI had a hand in the post: an agent wrote it, or it records AI text.
    pub fn by_ai(&self) -> bool {
        self.author.is_agent() || self.post.extras.made.is_some()
    }
}

/// A caption and its value, side by side.
fn row(caption: String, value: String, theme: &ThemeTokens) -> Div {
    let caption = div().w(theme.data_label_width).flex_none().text_size(theme.font_size_2xs).font_weight(FontWeight::BOLD).text_color(theme.text_muted).child(caption);
    let value = div().flex_1().min_w_0().text_size(theme.font_size_xs).text_color(theme.text_secondary).child(value);
    div().flex().items_start().gap(theme.spacing_sm).child(caption).child(value)
}

/// The run block, or `None` when AI had no hand in the post.
pub(super) fn run_block(view: &BehindPost<'_>, theme: &ThemeTokens) -> Option<Div> {
    if !view.by_ai() {
        return None;
    }
    let made = view.post.extras.made.as_deref();
    let writer = writer_text(view.post, view.author, view.name_of).map(|name| row(t!("provenance.caption.written_by").to_string(), name, theme));
    let asked = made.map(|made| row(t!("provenance.caption.asked").to_string(), asked_text(&made.asked), theme));
    let when = crate::ui::format::date_time(view.post.created_at);
    let rows = div()
        .flex()
        .flex_col()
        .gap(theme.spacing_xs)
        .children(writer)
        .child(row(t!("provenance.caption.model").to_string(), model_text(made), theme))
        .children(asked)
        .child(row(t!("provenance.caption.when").to_string(), when, theme))
        .child(row(t!("provenance.caption.where").to_string(), where_text(made), theme));
    Some(rows.children(ask_again(view, theme)))
}

/// "Ask <agent> again".
fn ask_again(view: &BehindPost<'_>, theme: &ThemeTokens) -> Option<Div> {
    let ask = view.ask_again.clone()?;
    let label = t!("provenance.ask_again", name = view.author.name.as_str()).to_string();
    let button = Button::new(dev_ids::BEHIND_ASK_AGAIN).outline().small().icon(Icon::new(LucideIcon::Sparkles)).label(label).on_click(move |_, window, cx| ask(window, cx));
    Some(div().pt(theme.spacing_xs).flex().child(button.into_any_element()))
}
