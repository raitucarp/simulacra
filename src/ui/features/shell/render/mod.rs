//! Root render: title bar, the three resizable columns and the floating overlays.

mod center;
mod columns;
mod drawer;
mod guides; // the guide card over the center column
mod navigation;
mod image_ideas;
mod conjure; // agent from a description
mod import;
mod knowledge; // sb F2: the Library / Saved switch
mod media;
mod overlays;
mod post_actions;
mod semantic;
mod settings;
mod sidebars;
mod usage; // P12: the usage meter
mod workspace;
mod workspaces; // the welcome and the rename dialog

use super::binder::Binder;
use super::view::AppView;
use crate::ui::components::DevId;
use crate::ui::keymap::SHELL_KEY_CONTEXT;
use crate::ui::render_stats;
use crate::ui::responsive::LayoutClass;
use gpui_kit::*;

/// Name of the root view in the dev render counter.
const ROOT_STATS_NAME: &str = "AppView";

impl Render for AppView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        render_stats::record(ROOT_STATS_NAME);
        self.sync_views(window, cx);
        let bind = Binder::new(cx);
        let class = LayoutClass::of_window(window, &self.theme);
        let columns = self.journal_focus_view().unwrap_or_else(|| self.render_columns(class, window.viewport_size().width).into_any_element());
        let root = div()
            .w_full()
            .h_full()
            .bg(self.theme.bg_app)
            .relative()
            // Global shortcuts (the central keymap's `RunCommand`) reach the shell from anywhere
            .key_context(SHELL_KEY_CONTEXT)
            .track_focus(&self.palette.shell_focus)
            .on_action(cx.listener(Self::on_run_command)).on_action(cx.listener(Self::on_open_docs_page)).on_action(cx.listener(Self::on_open_profile_action)) // WS6; avatars
            .on_key_down(cx.listener(Self::on_shell_key))
            .flex()
            .flex_col();
        let shell = self.with_import_listeners(self.with_activity_listeners(root, cx), cx) // X4: activity keeps unlocked posts open
            .child(self.title_bar(&bind, cx))
            // Fully Resizable Multi-Column Layout Container
            .child(div().w_full().flex_1().min_h_0().overflow_hidden().child(columns))
            .children(self.right_drawer(&bind, class))
            .children(self.settings_modal(&bind, class, cx))
            .children(self.workspace_popover(&bind)).children(self.workspace_rename(&bind))
            .children(self.composer_modal_view(cx)).children(self.text_studio_panel(&bind, cx)) // the Text studio docks right, over the editor too
            .children(self.welcome_overlay(&bind))
            .children(self.indexing_indicator(&bind)).children(self.job_pills()) // U-12, U-10
            .children(self.similar_sheet(&bind))
            .children(self.post_actions_sheet(&bind)).children(self.atomic_sheet_overlay(&bind)).children(self.image_ideas_sheet(&bind)).children(self.conjure_sheet(&bind))
            .children(self.palette.palette.clone())
            .children(self.shortcut_sheet(&bind))
            .children(self.import_sheet(&bind, cx))
            .children(self.capture_box(&bind)).children(self.paste_chip(&bind)) // U-08: a paste waits for Save or Dismiss
            .children(self.learn_sheet(cx))
            .children(self.drop_hint(cx))
            .children(self.lightbox(&bind)).children(self.data_overlay(&bind)).children(self.unlock_overlay(&bind)) // sb F2; X4
            .children(self.celebration_layer(cx)); // WS4
        div().dev_id(crate::ui::dev_ids::SHELL).size_full().child(shell) // WS1
    }
}

impl AppView {
    /// Render hook: focus, then every child view and background index brought up to date.
    fn sync_views(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.claim_idle_focus(window, cx);
        self.focus_open_tour(window, cx);
        self.sync_composer_view(cx);
        self.sync_stream(cx);
        self.sync_mind_graph(cx);
        self.sync_vault(cx);
        self.sync_semantic_index(window, cx);
        self.sync_media(window, cx);
        self.sync_review(window, cx);
        self.sync_insights(cx);
        self.sync_journal(window, cx);
        self.sync_arena(cx);
        self.sync_thinking(cx);
        self.sync_rules(window, cx); // if-then posts
        self.sync_canvas(cx); // research canvases
        self.sync_alchemy(cx);
        self.sync_journey(window, cx); // WS4: after everything it reads
        self.sync_lenses(cx); // sb F3
        self.sync_docs(cx); // WS6
        self.sync_forge_theme(cx);
        self.feed.relabel(self.chrome.current_language, window, cx);
    }

    /// The learn sheet, while open (sb C1b).
    fn learn_sheet(&self, cx: &App) -> Option<Entity<crate::ui::features::review::LearnSheet>> {
        self.review.learn.read(cx).is_open().then(|| self.review.learn.clone())
    }

    /// Pushes the active profile and theme into the isolated composer entities.
    fn sync_composer_view(&self, cx: &mut Context<Self>) {
        let current_profile = self.state.current_profile();
        let current_theme = &self.theme;
        let shorthand = self.state.preferences().writing.symbol_shorthand;
        let limit = crate::import::plan::effective_post_limit(self.state.preferences().writing.post_length_limit);
        let autosave = self.state.preferences().writing.autosave_seconds; // U-02: Settings › Writing › Autosave drafts every
        self.feed.composer_view.update(cx, |composer, cx| {
            composer.set_profile(current_profile, cx);
            composer.set_theme(current_theme, cx);
            composer.set_autosave_seconds(autosave);
        });
        self.composer_modal.update(cx, |panel, cx| {
            panel.set_profile(current_profile, cx);
            panel.set_theme(current_theme, cx);
            panel.set_shorthand(shorthand, cx); // T5
            panel.set_post_limit(limit, cx); // Settings › Writing › Post length
            panel.set_autosave_seconds(autosave);
        });
        let media_dir = self.state.media_dir();
        self.composer_modal.update(cx, |panel, _| panel.set_media_dir(media_dir));
        self.journal.panel.update(cx, |panel, _| panel.set_autosave_seconds(autosave));
    }
}
