//! Options of the two startup windows: the small, chrome-less splash window and the main
//! window, which opens hidden and maximized and is shown once everything has loaded.

use super::launch::{park, LaunchMode};
use crate::theme::ThemeTokens;
use gpui_kit::component::TitleBar;
use gpui_kit::*;

/// The windows' app id: on Linux the taskbar and dock find the app's icon by it, in the installed
/// `simulacra.desktop`.
const APP_ID: &str = "simulacra";

/// A small, centred, fixed-size window without title bar chrome (the splash paints its own
/// drag area). In the background launch mode it opens hidden and unfocused, to be parked.
pub fn splash_window_options(theme: &ThemeTokens, cx: &App) -> WindowOptions {
    let splash = size(theme.splash_window_width, theme.splash_window_height);
    let background = LaunchMode::current().is_background();
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, splash, cx))),
        is_resizable: false,
        is_minimizable: false,
        show: !background,
        focus: !background,
        app_id: Some(APP_ID.to_string()),
        ..TitleBar::window_options()
    }
}

/// The main window: maximized, restoring to a centred window of the default size, and hidden
/// until [`Window::activate_window`] shows it. In the background launch mode it is a window of
/// the requested client size that is parked, never activated.
pub fn main_window_options(theme: &ThemeTokens, cx: &App) -> WindowOptions {
    let restore = size(theme.window_default_width, theme.window_default_height);
    let bounds = match LaunchMode::current().client_size() {
        Some(client) => WindowBounds::Windowed(Bounds::centered(None, client, cx)),
        None => WindowBounds::Maximized(Bounds::centered(None, restore, cx)),
    };
    WindowOptions {
        window_bounds: Some(bounds),
        window_min_size: Some(size(theme.window_min_width, theme.window_min_height)),
        show: false,
        focus: !LaunchMode::current().is_background(),
        app_id: Some(APP_ID.to_string()),
        ..TitleBar::window_options()
    }
}

/// Shows a window: activated normally, parked off-screen without focus in the background mode
/// (at `client` size, or its current one).
pub fn show_window(window: &mut Window, client: Option<Size<Pixels>>, cx: &App) {
    if !LaunchMode::current().is_background() {
        return window.activate_window();
    }
    let primary = cx.primary_display().map(|display| display.bounds()).unwrap_or_default();
    let bottom_left = (f32::from(primary.origin.x), f32::from(primary.origin.y + primary.size.height));
    park(window, client.unwrap_or_else(|| window.viewport_size()), bottom_left, cx);
}
