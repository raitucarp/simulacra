//! The Windows side of the background launch mode: parking and sizing a window through its
//! native handle without activating it.

use gpui_kit::{App, Pixels, Size, Window};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::WindowsAndMessaging::{GetClientRect, GetWindowRect, SetWindowPos, HWND_BOTTOM, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOZORDER, SWP_SHOWWINDOW};

/// Runs `f` with the window's handle and scale factor on the UI thread once the current
/// update is over: a window being updated cannot take the size messages `SetWindowPos`
/// sends (gpui's own `resize` defers the same way).
pub(super) fn later(window: &Window, cx: &App, f: impl FnOnce(HWND, f32) + 'static) {
    let Some(hwnd) = hwnd(window) else { return };
    let scale = window.scale_factor();
    cx.foreground_executor().spawn(async move { f(hwnd, scale) }).detach();
}

/// Shows the window off-screen below the primary monitor, at the bottom of the z-order.
pub(super) fn park(hwnd: HWND, scale: f32, client: Size<Pixels>, (left, bottom): (f32, f32)) {
    let device = |logical: f32| (logical * scale).round() as i32;
    let (x, y) = (device(left + super::PARK_OFFSET.0), device(bottom + super::PARK_OFFSET.1));
    let (w, h) = (device(f32::from(client.width)), device(f32::from(client.height)));
    // SAFETY: the handle is a live window's own HWND, used on the UI thread.
    let parked = unsafe { SetWindowPos(hwnd, Some(HWND_BOTTOM), x, y, w, h, SWP_NOACTIVATE | SWP_SHOWWINDOW) };
    if let Err(err) = parked {
        eprintln!("simulacra: could not park the window off-screen: {err}");
    }
}

/// The native handle of `window`.
pub(super) fn hwnd(window: &Window) -> Option<HWND> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let handle = HasWindowHandle::window_handle(window).ok()?;
    match handle.as_raw() {
        RawWindowHandle::Win32(win32) => Some(HWND(win32.hwnd.get() as *mut _)),
        _ => None,
    }
}

/// Sizes the window so its client area is `client`, keeping its place and z-order and
/// never activating it.
pub(super) fn resize_quietly(hwnd: HWND, scale: f32, client: Size<Pixels>) {
    let device = |logical: Pixels| (f32::from(logical) * scale).round() as i32;
    let (mut outer, mut inner) = (RECT::default(), RECT::default());
    // SAFETY: the handle is this live window's own HWND; the rects are local out-parameters.
    unsafe {
        if GetWindowRect(hwnd, &mut outer).is_err() || GetClientRect(hwnd, &mut inner).is_err() {
            return;
        }
        let frame = ((outer.right - outer.left) - (inner.right - inner.left), (outer.bottom - outer.top) - (inner.bottom - inner.top));
        let (w, h) = (device(client.width) + frame.0, device(client.height) + frame.1);
        if let Err(err) = SetWindowPos(hwnd, None, 0, 0, w, h, SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE) {
            eprintln!("simulacra: could not resize the window: {err}");
        }
    }
}
