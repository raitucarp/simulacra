//! The background launch mode for automation (`SIMULACRA_WINDOW=background`): the splash and
//! the main window open without taking focus and, on Windows, are parked off-screen just below
//! the primary monitor (keeping its scale factor), the main one at a fixed client size
//! (`SIMULACRA_WINDOW_SIZE=1440x900`). Nothing ever activates them, so a capture run never takes
//! over the desktop; they still draw every frame, and the developer API reads them back.

use gpui_kit::{px, size, App, Pixels, Size, Window};

/// `background` selects the mode.
pub const WINDOW_ENV: &str = "SIMULACRA_WINDOW";
/// `<width>x<height>` of the main window's client area in background mode.
pub const WINDOW_SIZE_ENV: &str = "SIMULACRA_WINDOW_SIZE";
/// Client size when none (or an unreadable one) is given.
pub const DEFAULT_SIZE: (f32, f32) = (1440.0, 900.0);
/// Where a parked window waits: this far right of the primary monitor's left edge and below its
/// bottom edge (logical pixels). Only Windows parks windows.
#[cfg(target_os = "windows")]
const PARK_OFFSET: (f32, f32) = (40.0, 120.0);

/// How the windows open.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LaunchMode {
    Normal,
    Background { width: f32, height: f32 },
}

impl LaunchMode {
    /// The mode `window` and `window_size` (the environment's values) ask for.
    pub fn parse(window: Option<&str>, window_size: Option<&str>) -> Self {
        if !window.is_some_and(|mode| mode.trim().eq_ignore_ascii_case("background")) {
            return Self::Normal;
        }
        let parsed = window_size.and_then(|text| {
            let (w, h) = text.trim().split_once(['x', 'X'])?;
            Some((w.trim().parse::<f32>().ok()?, h.trim().parse::<f32>().ok()?))
        });
        let (width, height) = parsed.filter(|(w, h)| *w >= 320.0 && *h >= 240.0).unwrap_or(DEFAULT_SIZE);
        Self::Background { width, height }
    }

    /// The mode of this process.
    pub fn current() -> Self {
        static MODE: std::sync::OnceLock<LaunchMode> = std::sync::OnceLock::new();
        *MODE.get_or_init(|| Self::parse(std::env::var(WINDOW_ENV).ok().as_deref(), std::env::var(WINDOW_SIZE_ENV).ok().as_deref()))
    }

    pub fn is_background(self) -> bool {
        matches!(self, Self::Background { .. })
    }

    /// The main window's client size in background mode.
    pub fn client_size(self) -> Option<Size<Pixels>> {
        match self {
            Self::Normal => None,
            Self::Background { width, height } => Some(size(px(width), px(height))),
        }
    }
}

/// Shows `window` without activating it, parked off-screen (Windows), at `client` size.
pub fn park(window: &mut Window, client: Size<Pixels>, primary_bottom_left: (f32, f32), cx: &App) {
    #[cfg(target_os = "windows")]
    native::later(window, cx, move |hwnd, scale| {
        native::park(hwnd, scale, client, primary_bottom_left);
        native::resize_quietly(hwnd, scale, client);
    });
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (primary_bottom_left, cx);
        window.resize(client);
    }
}

/// Sets the client size without activating the window or changing its z-order (on Windows
/// gpui's own `resize` lets `SetWindowPos` activate the window, which would take the focus).
pub fn set_client_size(window: &mut Window, client: Size<Pixels>, cx: &App) {
    #[cfg(target_os = "windows")]
    native::later(window, cx, move |hwnd, scale| native::resize_quietly(hwnd, scale, client));
    #[cfg(not(target_os = "windows"))]
    {
        let _ = cx;
        window.resize(client);
    }
}

#[cfg(target_os = "windows")]
mod native;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn background_mode_reads_its_size_or_falls_back() {
        assert_eq!(LaunchMode::parse(None, Some("800x600")), LaunchMode::Normal);
        assert_eq!(LaunchMode::parse(Some("normal"), None), LaunchMode::Normal);
        assert_eq!(LaunchMode::parse(Some(" Background "), Some("1280x800")), LaunchMode::Background { width: 1280.0, height: 800.0 });
        let fallback = LaunchMode::Background { width: DEFAULT_SIZE.0, height: DEFAULT_SIZE.1 };
        assert_eq!(LaunchMode::parse(Some("background"), Some("huge")), fallback);
        assert_eq!(LaunchMode::parse(Some("background"), Some("10x10")), fallback);
        assert!(fallback.is_background() && fallback.client_size().is_some());
    }
}
