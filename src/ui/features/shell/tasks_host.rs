//! The Tasks page in the shell (D9): what it is narrowed to, and its events: filters change
//! in place, a box ticks the item in its post, and the line under it opens the post.

use super::binder::Binder;
use super::view::AppView;
use crate::domain::todo::tasks::TaskFilter;
use crate::state::NavigationTab;
use crate::ui::features::tasks::{render_tasks_page, TasksEvent, TasksView};
use gpui_kit::*;
use std::rc::Rc;

/// What the Tasks page keeps for the session.
#[derive(Debug, Clone, Default)]
pub struct TasksHost {
    pub filter: TaskFilter,
    /// To-dos just ticked done, kept listed (struck through) for a moment (U-09).
    pub lingering: Vec<(crate::domain::PostId, usize)>,
}

impl AppView {
    /// The Tasks page as it stands.
    pub(super) fn tasks_page(&self, bind: &Binder) -> AnyElement {
        let today = crate::time::local_now().date();
        let filter = &self.tasks.filter;
        let view = TasksView { rows: self.task_rows_now(today), contexts: self.state.task_contexts(), filter, today, on_event: Rc::new(bind.with(Self::on_tasks_event)) };
        render_tasks_page(view, &self.state, &self.theme)
    }

    fn on_tasks_event(&mut self, event: TasksEvent, window: &mut Window, cx: &mut Context<Self>) {
        let filter = &mut self.tasks.filter;
        match event {
            TasksEvent::Due(due) => filter.due = due,
            TasksEvent::Priority(priority) => filter.priority = priority,
            TasksEvent::Context(context) => filter.context = context,
            TasksEvent::ToggleClosed => filter.show_closed = !filter.show_closed,
            TasksEvent::Tick(id, index) => self.toggle_todo(&id, index, window, cx),
            TasksEvent::OpenPost(id) => {
                self.select_nav(NavigationTab::Timeline, window, cx);
                self.select_post(id, window, cx);
            }
        }
        cx.notify();
    }
}

impl AppView {
    /// The rows the filter admits, plus the to-dos just ticked done (still struck through).
    fn task_rows_now(&self, today: jiff::civil::Date) -> Vec<crate::domain::todo::tasks::TaskRow> {
        let filter = &self.tasks.filter;
        let wide = TaskFilter { show_closed: true, ..filter.clone() };
        let lingers = |row: &crate::domain::todo::tasks::TaskRow| self.tasks.lingering.iter().any(|(post, index)| post == &row.post_id && *index == row.entry.index);
        self.state.task_rows(&wide, today).into_iter().filter(|row| filter.show_closed || !row.entry.state.is_closed() || lingers(row)).collect()
    }
}
