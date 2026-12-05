//! The card's rule marks (if-then posts): ⚡ on a post a rule watches, its tooltip naming the
//! rules; "by rule" on a post a rule wrote. Each opens the rule in the editor.

use super::events::DataEvent;
use super::post_menu::DataControls;
use super::text::tr;
use crate::domain::post::Post;
use crate::domain::PostId;
use crate::theme::ThemeTokens;
use crate::ui::icons::LucideIcon;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::Icon;
use gpui_kit::*;

const WATCHED_ID_PREFIX: &str = "post-rule-watched-";
const BY_RULE_ID_PREFIX: &str = "post-by-rule-";

fn opens(id: String, tip: String, controls: &DataControls, post: &Post, rule: PostId, hover: Rgba) -> Stateful<Div> {
    let (on_event, post) = (controls.on_event.clone(), post.id.clone());
    div()
        .id(SharedString::from(id))
        .flex_none()
        .flex()
        .items_center()
        .cursor_pointer()
        .hover(move |style| style.text_color(hover))
        .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
        .on_click(move |_, window, cx| on_event(DataEvent::Rule(post.clone(), Some(rule.clone())), window, cx))
}

/// ⚡ while a rule watches the post, then "by rule" when a rule wrote it.
pub fn render_rule_marks(post: &Post, controls: &DataControls, theme: &ThemeTokens) -> Option<AnyElement> {
    let watched = controls.facts.rules.first().map(|(rule, _)| {
        let tip = std::iter::once(tr("rules.mark.watched")).chain(controls.facts.rules.iter().map(|(_, words)| format!("· {words}"))).collect::<Vec<_>>().join("\n");
        let icon = Icon::new(LucideIcon::Zap).size(theme.icon_size_xs).text_color(theme.accent_brand);
        opens(format!("{WATCHED_ID_PREFIX}{}", post.id), tip, controls, post, rule.clone(), theme.text_secondary).child(icon)
    });
    let by_rule = post.extras.by_rule.as_ref().map(|rule| {
        let text = div().text_size(theme.font_size_2xs).text_color(theme.text_muted).child(tr("rules.mark.by_rule"));
        opens(format!("{BY_RULE_ID_PREFIX}{}", post.id), tr("rules.mark.by_rule_tooltip"), controls, post, rule.clone(), theme.text_secondary).child(text)
    });
    if watched.is_none() && by_rule.is_none() {
        return None;
    }
    Some(div().flex_none().flex().items_center().gap(theme.spacing_xs).children(watched).children(by_rule).into_any_element())
}
