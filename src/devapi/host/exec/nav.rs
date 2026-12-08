//! Going places: tabs, Settings, palette commands, posts, the composer, the palette and gpui
//! actions, each through the shell's own handlers (as a click or shortcut would).

use super::window::with_view;
use crate::devapi::error::{DevError, DevResult};
use crate::devapi::params::Params;
use crate::state::NavigationTab;
use crate::ui::features::command_palette::{spec, CommandId, PaletteMode};
use crate::ui::features::composer::ComposerModalMode;
use crate::ui::features::settings::SettingsTab;
use crate::ui::features::shell::AppView;
use gpui_kit::{App, Context, Window};
use serde_json::{json, Value};

/// Every navigation tab with its API id.
pub const TABS: &[(&str, NavigationTab)] = &[
    ("timeline", NavigationTab::Timeline), ("knowledge", NavigationTab::Knowledge), ("agents", NavigationTab::AgentLab),
    ("personas", NavigationTab::PersonaLab), ("mind_graph", NavigationTab::MindGraph), ("review", NavigationTab::Review),
    ("appearance", NavigationTab::Appearance), ("insights", NavigationTab::Insights), ("journal", NavigationTab::Journal), ("journey", NavigationTab::Journey),
    ("arena", NavigationTab::Arena), ("tasks", NavigationTab::Tasks), ("search", NavigationTab::Search), ("docs", NavigationTab::Docs), ("rules", NavigationTab::Rules), ("publications", NavigationTab::Publications), ("alchemy", NavigationTab::Alchemy), ("text_studio", NavigationTab::TextStudio), ("canvas", NavigationTab::Canvas), ("versions", NavigationTab::Versions), ("frames", NavigationTab::Frames),
];

/// The API id of `tab`.
pub fn tab_id(tab: NavigationTab) -> &'static str {
    TABS.iter().find(|(_, t)| *t == tab).map_or("timeline", |(id, _)| id)
}

/// Where the main window is.
pub fn route(view: &AppView, cx: &App) -> Value {
    json!({
        "tab": tab_id(view.state.active_tab),
        "settingsOpen": view.chrome.is_settings_open,
        "settingsTab": view.chrome.active_settings_tab.id(),
        "composerOpen": view.composer_modal.read(cx).is_open(),
        "paletteOpen": view.palette.palette.is_some(),
        "shortcutsOpen": view.palette.is_sheet_open,
        "forgeOpen": view.forge.is_some(),
        "onboardingOpen": view.chrome.is_onboarding_open,
        "selectedPost": view.feed.selected_thread_post_id.as_ref().map(|id| id.as_str()),
        "docsPage": view.docs.page(cx),
    })
}

pub fn call(name: &str, params: &Params, cx: &mut App) -> DevResult<Value> {
    with_view(cx, |view, window, cx| {
        match name {
            "nav.current" => {}
            "nav.go" => go(view, params, window, cx)?,
            "settings.open" => view.open_settings_tab(parse_settings_tab(params.str("tab").unwrap_or("general"))?, window, cx),
            "settings.close" if view.chrome.is_settings_open => view.close_settings(window, cx),
            "settings.close" => {}
            "post.reveal" => reveal(view, params.req_str("id")?, window, cx)?,
            "composer.open" => composer(view, params, window, cx)?,
            "palette.open" => view.open_palette(parse_palette(params.str("mode").unwrap_or("everything"))?, window, cx),
            "commands.run" => return run_command(view, params.req_str("key")?, window, cx),
            other => return Err(DevError::internal(format!("{other} is not a navigation method"))),
        }
        Ok(route(view, cx))
    })
}

/// Opens a tab; the docs also on a page (and section) of theirs.
fn go(view: &mut AppView, params: &Params, window: &mut Window, cx: &mut Context<AppView>) -> DevResult<()> {
    let tab = parse_tab(params.req_str("tab")?)?;
    let Some(page) = params.str("page").filter(|_| tab == NavigationTab::Docs) else {
        view.select_nav(tab, window, cx);
        return Ok(());
    };
    let (slug, anchor) = page.split_once('#').map_or((page, None), |(slug, anchor)| (slug, Some(anchor)));
    if crate::docs::library().meta(slug).is_none() {
        return Err(DevError::not_found(format!("no docs page `{slug}`")));
    }
    view.open_docs_at(slug, anchor, window, cx);
    Ok(())
}

fn parse_tab(id: &str) -> DevResult<NavigationTab> {
    TABS.iter().find(|(name, _)| *name == id).map(|(_, tab)| *tab).ok_or_else(|| {
        DevError::invalid_params(format!("no tab `{id}`; one of {}", TABS.iter().map(|(name, _)| *name).collect::<Vec<_>>().join(", ")))
    })
}

fn parse_settings_tab(id: &str) -> DevResult<SettingsTab> {
    SettingsTab::ALL.iter().copied().find(|tab| tab.id() == id).ok_or_else(|| {
        DevError::invalid_params(format!("no Settings category `{id}`; one of {}", SettingsTab::ALL.iter().map(|tab| tab.id()).collect::<Vec<_>>().join(", ")))
    })
}

fn parse_palette(mode: &str) -> DevResult<PaletteMode> {
    match mode {
        "everything" => Ok(PaletteMode::Everything),
        "commands" => Ok(PaletteMode::Commands),
        "semantic" => Ok(PaletteMode::Semantic),
        other => Err(DevError::invalid_params(format!("palette mode is everything, commands or semantic, not `{other}`"))),
    }
}

fn reveal(view: &mut AppView, id: &str, window: &mut Window, cx: &mut Context<AppView>) -> DevResult<()> {
    let post = view.state.get_post(&crate::domain::PostId::new(id)).map(|post| post.id.clone()).ok_or_else(|| DevError::not_found(format!("no post `{id}`")))?;
    view.reveal_post(post, window, cx);
    Ok(())
}

fn composer(view: &mut AppView, params: &Params, window: &mut Window, cx: &mut Context<AppView>) -> DevResult<()> {
    let mode = params.str("mode").unwrap_or("new_thread");
    let post = || -> DevResult<Box<crate::domain::post::AuthoredPost>> {
        let id = params.str("post").ok_or_else(|| DevError::invalid_params(format!("mode `{mode}` needs `post`")))?;
        let post = view.state.get_post(&crate::domain::PostId::new(id)).ok_or_else(|| DevError::not_found(format!("no post `{id}`")))?;
        Ok(Box::new(view.state.authored(post)))
    };
    let mode = match mode {
        "new_thread" => ComposerModalMode::NewThread,
        "reply" => ComposerModalMode::Reply(post()?),
        "quote" => ComposerModalMode::Quote(post()?),
        "edit" => ComposerModalMode::Edit(post()?),
        other => return Err(DevError::invalid_params(format!("composer mode is new_thread, reply, quote or edit, not `{other}`"))),
    };
    view.open_composer_modal(mode, window, cx);
    Ok(())
}

fn run_command(view: &mut AppView, key: &str, window: &mut Window, cx: &mut Context<AppView>) -> DevResult<Value> {
    let id = CommandId::from_wire_key(key).ok_or_else(|| DevError::not_found(format!("no command `{key}`; commands.list names them")))?;
    if !spec(id).is_runnable() {
        return Err(DevError::new(crate::devapi::error::ErrorKind::NotImplemented, format!("`{key}` is planned but does nothing yet")));
    }
    view.run_command(id, window, cx);
    Ok(json!({ "ok": true, "message": format!("ran {key}") }))
}
