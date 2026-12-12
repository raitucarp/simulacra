//! The Tasks page (D9): every to-do of the user's posts in one list, soonest first, with
//! filters for due day, priority and context. A box ticks the item in its post; the line
//! under it opens the post.

mod filters;
#[cfg(test)]
mod tests;

use crate::ui::components::{art_state, hero_band, observed, ArtState, DevId, KeyboardStop};
use crate::ui::illustration::{GuideKey, Illustration};
use crate::ui::motion::MotionExt;
use crate::ui::dev_ids;
use crate::domain::todo::tasks::{DueFilter, TaskFilter, TaskRow};
use crate::domain::PostId;
use crate::state::AppState;
use crate::theme::ThemeTokens;
use crate::ui::features::guides::{coach_mark, CoachMark};
use crate::ui::features::post::{render_task_row, BodyLinks};
use crate::ui::icons::LucideIcon;
use crate::ui::menus::{render_menu, MenuItem, MenuSpec, MenuText};
use gpui_kit::component::menu::ContextMenuExt;
use gpui_kit::*;
use jiff::civil::Date;
use rust_i18n::t;
use std::rc::Rc;

const ROOT_ID: &str = dev_ids::TASKS;
const OPEN_ID: &str = "tasks-open-post";
const CARD_ID: &str = dev_ids::TASK_CARD;
const ENTER_ID: &str = "tasks-enter";

/// Everything the Tasks page asks the shell to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TasksEvent {
    Due(DueFilter),
    Priority(Option<u8>),
    Context(Option<String>),
    ToggleClosed,
    /// Ticks the to-do at this index of the post.
    Tick(PostId, usize),
    OpenPost(PostId),
}

pub type TasksAction = Rc<dyn Fn(TasksEvent, &mut Window, &mut App) + 'static>;

/// What the page shows.
pub struct TasksView<'a> {
    pub rows: Vec<TaskRow>,
    pub contexts: Vec<String>,
    pub filter: &'a TaskFilter,
    pub today: Date,
    pub on_event: TasksAction,
}

fn open_line(row: &TaskRow, state: &AppState, on_event: &TasksAction, theme: &ThemeTokens) -> Stateful<Div> {
    let first = state.get_post(&row.post_id).and_then(|post| post.content.lines().find(|line| !line.trim().is_empty())).unwrap_or_default().trim().to_string();
    let (on_event, id, hover) = (on_event.clone(), row.post_id.clone(), theme.text_secondary);
    div()
        .id(SharedString::from(format!("{OPEN_ID}-{}-{}", row.post_id, row.entry.index)))
        .pl(theme.todo_indent)
        .truncate()
        .cursor_pointer()
        .text_size(theme.font_size_xs)
        .text_color(theme.text_muted)
        .hover(move |style| style.text_color(hover))
        .pressable(theme, t!("todo.tasks.in_post", post = first.clone()).to_string(), Rc::new(move |window, cx| on_event(TasksEvent::OpenPost(id.clone()), window, cx))) // P15: also where Shift+F10 opens the card's menu
        .child(t!("todo.tasks.in_post", post = first).to_string())
}

/// M1: a to-do's right-click menu: tick it (or reopen it) in its post, and open the post.
fn task_menu(row: &TaskRow, on_event: &TasksAction) -> MenuSpec {
    let event = |event: TasksEvent| {
        let on_event = on_event.clone();
        move |window: &mut Window, cx: &mut App| on_event(event.clone(), window, cx)
    };
    let done = row.entry.state == crate::domain::symbols::EntryState::Done;
    let (key, icon) = if done { ("symbols.action.open", LucideIcon::RotateCcw) } else { ("symbols.action.done", LucideIcon::Check) };
    let tick = MenuItem::new("task.tick", MenuText::key(key)).icon(icon).on_click(event(TasksEvent::Tick(row.post_id.clone(), row.entry.index)));
    let open = MenuItem::new("task.open_post", MenuText::key("menus.task.open_post")).icon(LucideIcon::ExternalLink).on_click(event(TasksEvent::OpenPost(row.post_id.clone())));
    MenuSpec::of([tick, open])
}

fn task_card(row: &TaskRow, state: &AppState, on_event: &TasksAction, theme: &ThemeTokens) -> impl IntoElement {
    let (tick, id) = (on_event.clone(), row.post_id.clone());
    let toggle: crate::ui::features::post::TodoToggle = Rc::new(move |index, window, cx| tick(TasksEvent::Tick(id.clone(), index), window, cx));
    let body = render_task_row(&row.entry, row.post_id.as_str(), row.written, state, theme, &BodyLinks::default(), Some(toggle));
    let menu = task_menu(row, on_event);
    let card_id = SharedString::from(format!("{CARD_ID}-{}-{}", row.post_id, row.entry.index));
    let card = div().id(card_id).w_full().flex().flex_col().gap(theme.spacing_3xs).py(theme.spacing_xs).border_b(theme.border_width_hairline).border_color(theme.border_subtle).child(body).child(open_line(row, state, on_event, theme));
    observed(card).context_menu(move |popup, window, cx| render_menu(popup, &menu, window, cx))
}

/// The page: a header with the count, the filters, then the list (or why it is empty).
pub fn render_tasks_page(view: TasksView<'_>, state: &AppState, theme: &ThemeTokens) -> AnyElement {
    let title = div().text_size(theme.font_size_xl).font_weight(FontWeight::SEMIBOLD).text_color(theme.text_primary).child(t!("todo.tasks.title").to_string());
    let count = div().text_size(theme.font_size_sm).text_color(theme.text_muted).child(crate::i18n::t_count("todo.tasks.count", view.rows.len()));
    let titles = div().flex().items_baseline().gap(theme.control_gap).child(title).child(count);
    let header = hero_band(theme).flex().items_center().gap(theme.control_gap).child(titles).children(coach_mark(CoachMark::TaskFilters, theme));
    let list = if view.rows.is_empty() {
        art_state(ArtState::hint(Illustration::scene(GuideKey::Tasks), t!("todo.tasks.empty").to_string()), theme).child(crate::ui::features::docs::learn_more(crate::docs::LearnTopic::Tasks, theme)).py(theme.section_gap)
    } else {
        let cards = view.rows.iter().enumerate().map(|(n, row)| div().w_full().child(task_card(row, state, &view.on_event, theme)).stagger_in(SharedString::from(format!("{ENTER_ID}-{}-{}", row.post_id, row.entry.index)), n, theme));
        div().flex().flex_col().children(cards)
    };
    let column = div().w_full().max_w(theme.tasks_page_max_width).flex().flex_col().gap(theme.section_gap).child(header).child(filters::render_filters(&view, theme)).child(list);
    div().dev_id(ROOT_ID).size_full().overflow_y_scroll().bg(theme.bg_app).flex().justify_center().items_start().px(theme.panel_padding).py(theme.panel_padding).child(column).into_any_element()
}
