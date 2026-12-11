//! "Rules on this post" in the inspector (if-then posts): the rules watching the focused post
//! and the latest runs on it. A rule opens in the editor.

use crate::ui::components::KeyboardStop;
use super::inspector::InspectorContext;
use crate::domain::rules::title_of;
use crate::domain::Post;
use crate::ui::components::DevId;
use crate::ui::features::data::DataEvent;
use crate::ui::features::rules::sentence::{action, names_of};
use crate::ui::icons::LucideIcon;
use gpui_kit::component::Icon;
use gpui_kit::*;
use rust_i18n::t;

/// Runs listed under the rules.
const RECENT_RUNS: usize = 3;
const RULE_ID_PREFIX: &str = "inspector-rule-";

/// The section of the focused `post`; `None` while no rule watches it or ran on it.
pub(super) fn render_rules(ctx: &InspectorContext<'_>, post: &Post) -> Option<impl IntoElement> {
    let source = ctx.callbacks.data.as_ref()?;
    let (state, theme) = (ctx.state, ctx.theme);
    let names = names_of(state);
    let runs: Vec<_> = state.rules.log().all().iter().rev().filter(|run| run.post.as_ref() == Some(&post.id)).take(RECENT_RUNS).collect();
    let watching: Vec<_> = state.rules.watching(&post.id).collect();
    if watching.is_empty() && runs.is_empty() {
        return None;
    }
    let heading = div().text_size(theme.font_size_xs).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(t!("rules.menu.watching").to_string());
    let rules = watching.into_iter().map(|rule| {
        let (on_event, event, hover) = (source.on_event.clone(), DataEvent::Rule(post.id.clone(), Some(rule.id.clone())), theme.hover_bg);
        let icon = Icon::new(LucideIcon::Zap).size(theme.icon_size_xs).text_color(theme.accent_brand_text);
        let name = title_of(&rule.content);
        let words = div().flex_1().min_w_0().text_size(theme.font_size_xs).text_color(theme.text_secondary).child(name.clone());
        div().id(SharedString::from(format!("{RULE_ID_PREFIX}{}", rule.id))).p(theme.spacing_xs).rounded(theme.radius_sm).cursor_pointer().hover(move |style| style.bg(hover)).flex().items_start().gap(theme.inline_gap).child(icon).child(words).pressable(theme, name, std::rc::Rc::new(move |window, cx| on_event(event.clone(), window, cx)))
    });
    let runs = runs.into_iter().map(|run| {
        let did = run.done.iter().map(|a| action(&names, a)).collect::<Vec<_>>().join(&t!("rules.then_join"));
        let line = format!("{} · {did}", crate::ui::format::date_time(run.at));
        div().px(theme.spacing_xs).text_size(theme.font_size_2xs).text_color(theme.text_muted).child(line)
    });
    Some(div().dev_id(crate::ui::dev_ids::RULE_INSPECTOR).mx(theme.panel_padding).my(theme.spacing_sm).flex().flex_col().gap(theme.spacing_3xs).child(heading).children(rules).children(runs))
}
