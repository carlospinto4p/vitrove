//! The popup: where it opens, how tall it is, and opening and hiding it.
//!
//! The app runs through XWayland (`main.rs`). Under Wayland itself an app
//! can neither place its own window nor keep it off the taskbar, so the
//! popup could open nowhere near the tray icon.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewWindow};

use crate::log;

/// A rectangle in physical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
}

/// Where the top-left corner of a popup `w` by `h` goes when it is opened
/// from the point `at` (the cursor, on the tray icon): centred on it across,
/// above it when it is in the lower half of `area` and below it otherwise,
/// and kept inside `area`, the screen less its panels.
pub fn place(at: (i32, i32), w: u32, h: u32, area: Rect) -> (i32, i32) {
    let fit = |v: i32, start: i32, len: u32, size: u32| {
        v.min(start + len as i32 - size as i32).max(start)
    };
    let x = fit(at.0 - w as i32 / 2, area.x, area.w, w);
    let y = if at.1 > area.y + area.h as i32 / 2 {
        at.1 - h as i32
    } else {
        at.1
    };
    (x, fit(y, area.y, area.h, h))
}

/// A click on the tray icon takes the focus from the popup, which then
/// hides, just before the click itself arrives. A click this soon after
/// such a hide is that same click, and must not open the popup again.
const SAME_CLICK: Duration = Duration::from_millis(400);

/// Whether a click on the tray icon opens the hidden popup, given how long
/// ago it hid on losing the focus, if it did.
pub fn opens(since_focus_hide: Option<Duration>) -> bool {
    since_focus_hide.is_none_or(|d| d > SAME_CLICK)
}

/// What the popup remembers between calls.
#[derive(Default)]
pub struct Popup(Mutex<State>);

#[derive(Default)]
struct State {
    /// Where it was last opened from, in physical pixels.
    at: Option<(i32, i32)>,
    /// When it last hid on losing the focus.
    focus_hid: Option<Instant>,
}

fn state(app: &AppHandle) -> std::sync::MutexGuard<'_, State> {
    app.state::<Popup>()
        .inner()
        .0
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

fn main_window(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window("main")
}

fn warn<E: std::fmt::Display>(step: &str, r: Result<(), E>) {
    if let Err(e) = r {
        log::warn(&format!("could not {step} the popup: {e}"));
    }
}

/// The work area of the screen the popup was opened on, or else of the
/// screen it is on.
fn area(w: &WebviewWindow, at: Option<(i32, i32)>) -> Option<Rect> {
    let m = match at {
        Some((x, y)) => w.monitor_from_point(x.into(), y.into()).ok()?,
        None => w.current_monitor().ok()?,
    }?;
    let a = m.work_area();
    Some(Rect {
        x: a.position.x,
        y: a.position.y,
        w: a.size.width,
        h: a.size.height,
    })
}

/// Move the popup, at `size`, beside the point it was opened from. With no
/// such point, the window manager's place is kept.
fn put(w: &WebviewWindow, at: Option<(i32, i32)>, size: PhysicalSize<u32>) {
    let (Some(at), Some(area)) = (at, area(w, at)) else {
        return;
    };
    let (x, y) = place(at, size.width, size.height, area);
    warn("move", w.set_position(PhysicalPosition::new(x, y)));
}

/// Open the popup beside the cursor and give it the focus.
pub fn show(app: &AppHandle) {
    let Some(w) = main_window(app) else {
        return;
    };
    let at = app
        .cursor_position()
        .ok()
        .map(|c| (c.x.round() as i32, c.y.round() as i32));
    state(app).at = at;
    if let Ok(size) = w.outer_size() {
        put(&w, at, size);
    }
    warn("show", w.show());
    warn("focus", w.set_focus());
}

/// Hide the popup.
pub fn hide(app: &AppHandle) {
    if let Some(w) = main_window(app) {
        warn("hide", w.hide());
    }
}

/// Hide the popup because it lost the focus, such as to a click elsewhere.
pub fn hide_on_focus_loss(app: &AppHandle) {
    let Some(w) = main_window(app) else {
        return;
    };
    if w.is_visible().unwrap_or(false) {
        warn("hide", w.hide());
        state(app).focus_hid = Some(Instant::now());
    }
}

/// What a left click on the tray icon does: hide the popup when it is
/// open, open it when it is hidden.
pub fn toggle(app: &AppHandle) {
    let Some(w) = main_window(app) else {
        return;
    };
    if w.is_visible().unwrap_or(false) {
        hide(app);
    } else if opens(state(app).focus_hid.map(|t| t.elapsed())) {
        show(app);
    }
}

/// Make the popup `height` logical pixels tall, as the page's content is,
/// but no taller than the screen less its panels, and keep it beside the
/// point it was opened from.
pub fn fit(app: &AppHandle, height: f64) {
    let Some(w) = main_window(app) else {
        return;
    };
    let (Ok(scale), Ok(now)) = (w.scale_factor(), w.outer_size()) else {
        return;
    };
    let at = state(app).at;
    let mut h = (height * scale).ceil().max(1.0) as u32;
    if let Some(a) = area(&w, at) {
        h = h.min(a.h);
    }
    if h == now.height {
        return;
    }
    let size = PhysicalSize::new(now.width, h);
    warn("resize", w.set_size(size));
    put(&w, at, size);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 1920 by 1080 screen with a 44-pixel panel along the bottom.
    const AREA: Rect = Rect {
        x: 0,
        y: 0,
        w: 1920,
        h: 1036,
    };

    #[test]
    fn opens_above_a_tray_at_the_bottom_and_inside_the_screen() {
        // The tray icon near the bottom-right corner, on the panel.
        assert_eq!(place((1850, 1060), 460, 300, AREA), (1460, 736));
        // Near the middle of the panel, centred on the click.
        assert_eq!(place((960, 1060), 460, 300, AREA), (730, 736));
    }

    #[test]
    fn opens_below_a_tray_at_the_top() {
        let area = Rect { y: 44, ..AREA };
        assert_eq!(place((100, 20), 460, 300, area), (0, 44));
    }

    #[test]
    fn a_popup_taller_than_the_screen_starts_at_its_top() {
        assert_eq!(place((1850, 1060), 460, 2000, AREA).1, 0);
    }

    #[test]
    fn keeps_to_a_second_screen() {
        let right = Rect { x: 1920, ..AREA };
        assert_eq!(place((3830, 1060), 460, 300, right), (3380, 736));
    }

    #[test]
    fn the_click_that_took_the_focus_does_not_reopen_the_popup() {
        assert!(opens(None));
        assert!(!opens(Some(Duration::from_millis(50))));
        assert!(opens(Some(Duration::from_secs(2))));
    }
}
