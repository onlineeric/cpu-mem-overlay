//! Keeps the window behaving like an on-screen display rather than an app:
//! no Alt+Tab entry, never focused, never minimized, always topmost.

use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::Win32::Foundation::{COLORREF, HWND};
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowLongPtrW, IsIconic, SetLayeredWindowAttributes, SetTimer, SetWindowLongPtrW,
    SetWindowPos, ShowWindow, GWL_EXSTYLE, HWND_TOPMOST, LWA_ALPHA, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOSIZE, SW_SHOWNOACTIVATE, WS_EX_APPWINDOW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW,
};

const ENFORCE_TIMER_ID: usize = 0x0C50;
const ENFORCE_INTERVAL_MS: u32 = 1000;
const FULLY_OPAQUE: u8 = 255;

/// Starts a timer that re-applies the overlay behavior for the window's lifetime.
///
/// A window timer is used because eframe stops calling `App::update` while the
/// window is minimized, and winit overwrites extended styles it does not track.
pub(crate) fn enforce_overlay_behavior(window: &impl HasWindowHandle) {
    let Some(hwnd) = win32_handle(window) else {
        return;
    };
    // SAFETY: `hwnd` is a live window owned by this thread; Windows removes the
    // timer when the window is destroyed.
    unsafe {
        apply_overlay_behavior(hwnd);
        SetTimer(
            hwnd,
            ENFORCE_TIMER_ID,
            ENFORCE_INTERVAL_MS,
            Some(on_enforce_timer),
        );
    }
}

fn win32_handle(window: &impl HasWindowHandle) -> Option<HWND> {
    match window.window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(handle) => Some(HWND(handle.hwnd.get() as *mut _)),
        _ => None,
    }
}

fn overlay_ex_style(current: u32) -> u32 {
    (current | WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0) & !WS_EX_APPWINDOW.0
}

unsafe extern "system" fn on_enforce_timer(hwnd: HWND, _msg: u32, _timer_id: usize, _time: u32) {
    // SAFETY: Windows invokes this on the thread that owns `hwnd`, while it is alive.
    unsafe { apply_overlay_behavior(hwnd) };
}

/// Failures are ignored because the next timer tick retries.
///
/// # Safety
/// `hwnd` must be a live window owned by the calling thread.
unsafe fn apply_overlay_behavior(hwnd: HWND) {
    // SAFETY: the caller guarantees `hwnd` is live and owned by this thread.
    unsafe {
        let current = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        let wanted = overlay_ex_style(current);
        if wanted != current {
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, wanted as isize);
        }
        if wanted & WS_EX_LAYERED.0 != 0 {
            // winit makes click-through windows layered without setting their
            // opacity, and Windows does not draw them until it is set.
            let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), FULLY_OPAQUE, LWA_ALPHA);
        }
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        }
        let _ = SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::UI::WindowsAndMessaging::WS_EX_TRANSPARENT;

    #[test]
    fn overlay_ex_style_adds_tool_window_and_no_activate() {
        let style = overlay_ex_style(0);
        assert_eq!(style, WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0);
    }

    #[test]
    fn overlay_ex_style_removes_app_window() {
        let style = overlay_ex_style(WS_EX_APPWINDOW.0);
        assert_eq!(style & WS_EX_APPWINDOW.0, 0);
    }

    #[test]
    fn overlay_ex_style_preserves_click_through_flags() {
        let click_through = WS_EX_TRANSPARENT.0 | WS_EX_LAYERED.0;
        assert_eq!(
            overlay_ex_style(click_through) & click_through,
            click_through
        );
    }

    #[test]
    fn overlay_ex_style_is_idempotent() {
        let once = overlay_ex_style(WS_EX_APPWINDOW.0);
        assert_eq!(overlay_ex_style(once), once);
    }
}
