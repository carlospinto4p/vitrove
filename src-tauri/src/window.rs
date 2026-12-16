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
    /// Where it opens from, in physical pixels: where the tray icon was last
    /// clicked, or the screen's bottom-right corner before any click.
    at: Option<(i32, i32)>,
    /// Where its top-left corner was last put, in physical pixels.
    placed: Option<(i32, i32)>,
    /// How often it was moved back since it opened (`MOVE_BACKS`).
    moved_back: u32,
    /// When it last hid on losing the focus.
    focus_hid: Option<Instant>,
    /// Counts the mouse's crossings into and out of the popup, and its
    /// opens: a hide after leaving goes ahead only if nothing since.
    crossings: u64,
}

/// How long the mouse may be outside the popup before it hides: half a
/// second, asked by the owner on 2026-12-16 after trying one.
const LEAVE: Duration = Duration::from_millis(500);

/// The mouse left the popup: hide it after `LEAVE`, unless the mouse comes
/// back or the popup opens again first.
fn left(app: &AppHandle) {
    let mine = {
        let mut s = state(app);
        s.crossings += 1;
        s.crossings
    };
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(LEAVE);
        if state(&app).crossings == mine {
            log::info("hiding the popup: the mouse left it");
            hide(&app);
        }
    });
}

/// The mouse came into the popup: a hide waiting for it to stay out is off.
fn entered(app: &AppHandle) {
    state(app).crossings += 1;
}

/// Watch the popup's GTK window for the mouse leaving and entering it. A
/// click on the KDE panel moves no focus, so the popup cannot hide on
/// losing the focus there, and under XWayland it sees no clicks on Wayland
/// windows such as the panel. The web page saw neither `mouseleave` nor
/// `mouseout` when the mouse left, on 2026-12-16; GTK's window does.
#[cfg(target_os = "linux")]
pub fn watch_mouse(app: &AppHandle) {
    use gtk::gdk::{EventMask, NotifyType};
    use gtk::glib::Propagation;
    use gtk::prelude::*;

    let Some(w) = main_window(app) else {
        return;
    };
    let gw = match w.gtk_window() {
        Ok(gw) => gw,
        Err(e) => return log::warn(&format!("could not watch the mouse: {e}")),
    };
    gw.add_events(EventMask::ENTER_NOTIFY_MASK | EventMask::LEAVE_NOTIFY_MASK);
    // A crossing into or out of one of the popup's own parts, such as the
    // web page, is not the mouse leaving the popup.
    let a = app.clone();
    gw.connect_leave_notify_event(move |_, e| {
        if e.detail() != NotifyType::Inferior {
            left(&a);
        }
        Propagation::Proceed
    });
    let a = app.clone();
    gw.connect_enter_notify_event(move |_, e| {
        if e.detail() != NotifyType::Inferior {
            entered(&a);
        }
        Propagation::Proceed
    });
}

/// How many times the popup is moved back to its place each time it opens.
/// A window manager that keeps shifting it by a few pixels, such as to fit
/// a frame of its own, would otherwise be fought without end.
const MOVE_BACKS: u32 = 20;

/// Whether a popup put at `placed` and now at `now` goes back to its place:
/// it moved, by more than a pixel of rounding, and has not been moved back
/// `MOVE_BACKS` times already.
pub fn moves_back(placed: Option<(i32, i32)>, now: (i32, i32), moved_back: u32) -> bool {
    placed.is_some_and(|(x, y)| {
        ((now.0 - x).abs() > 1 || (now.1 - y).abs() > 1) && moved_back < MOVE_BACKS
    })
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

/// Move the popup, at `size`, beside the point it was opened from, and
/// remember the place. With no such point, the window manager's is kept.
fn put(app: &AppHandle, w: &WebviewWindow, at: Option<(i32, i32)>, size: PhysicalSize<u32>) {
    let (Some(at), Some(area)) = (at, area(w, at)) else {
        return;
    };
    let (x, y) = place(at, size.width, size.height, area);
    if state(app).placed.replace((x, y)) != Some((x, y)) {
        log::info(&format!(
            "popup {}x{} at {x},{y}, opened from {},{} on a work area {}x{} at {},{}",
            size.width, size.height, at.0, at.1, area.w, area.h, area.x, area.y
        ));
    }
    warn("move", w.set_position(PhysicalPosition::new(x, y)));
}

/// The bottom-right corner of `area`: where KDE keeps the tray unless its
/// panel is moved.
pub fn corner(area: Rect) -> (i32, i32) {
    (area.x + area.w as i32, area.y + area.h as i32)
}

/// Where a click on the tray icon was: the point the tray sends with it, or
/// the cursor when the tray sends none (0,0). The cursor is the last resort:
/// under XWayland it is only known over the app's own windows, so a click
/// on the panel, which is a Wayland window, reads wherever the cursor last
/// left one (on 2026-12-15 a click on the tray read 1909,557).
pub fn tray_point(sent: (i32, i32), cursor: Option<(i32, i32)>) -> Option<(i32, i32)> {
    if sent != (0, 0) {
        Some(sent)
    } else {
        cursor
    }
}

/// Open the popup from a click on the tray icon at `sent`, the point the
/// tray sent with it. The popup opens there, and later opens go there too.
pub fn show_from_tray(app: &AppHandle, sent: (i32, i32)) {
    let cursor = app
        .cursor_position()
        .ok()
        .map(|c| (c.x.round() as i32, c.y.round() as i32));
    let at = tray_point(sent, cursor);
    log::info(&format!(
        "tray click: sent {},{}, cursor {cursor:?}, using {at:?}",
        sent.0, sent.1
    ));
    if at.is_some() {
        state(app).at = at;
    }
    show(app);
}

/// Open the popup beside the tray, as far as it is known: where the tray
/// icon was last clicked, or else the bottom-right corner of the main
/// screen. Never at the cursor, which can be anywhere when the app is
/// started from the app menu.
pub fn show(app: &AppHandle) {
    let Some(w) = main_window(app) else {
        return;
    };
    let at = {
        let mut s = state(app);
        s.moved_back = 0;
        s.crossings += 1;
        if s.at.is_none() {
            s.at = app.primary_monitor().ok().flatten().map(|m| {
                let a = m.work_area();
                corner(Rect {
                    x: a.position.x,
                    y: a.position.y,
                    w: a.size.width,
                    h: a.size.height,
                })
            });
        }
        s.at
    };
    let size = w.outer_size().ok();
    if let Some(size) = size {
        put(app, &w, at, size);
    }
    warn("show", w.show());
    // The window manager places a window as it appears, over the place set
    // while it was hidden: put it back beside the tray icon. `keep_place`
    // moves it back again if the window manager moves it later.
    if let Some(size) = size {
        put(app, &w, at, size);
    }
    warn("focus", w.set_focus());
}

/// The popup moved to `now`, by the window manager or by a drag: put it
/// back where it belongs, beside the tray icon.
pub fn keep_place(app: &AppHandle, now: PhysicalPosition<i32>) {
    let Some(w) = main_window(app) else {
        return;
    };
    if !w.is_visible().unwrap_or(false) {
        return;
    }
    let placed = {
        let mut s = state(app);
        if !moves_back(s.placed, (now.x, now.y), s.moved_back) {
            return;
        }
        s.moved_back += 1;
        s.placed
    };
    if let Some((x, y)) = placed {
        warn("move", w.set_position(PhysicalPosition::new(x, y)));
    }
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

/// What a left click on the tray icon at `sent` (the point the tray sent
/// with it) does: hide the popup when it is open, open it when it is hidden.
pub fn toggle(app: &AppHandle, sent: (i32, i32)) {
    let Some(w) = main_window(app) else {
        return;
    };
    if w.is_visible().unwrap_or(false) {
        hide(app);
    } else if opens(state(app).focus_hid.map(|t| t.elapsed())) {
        show_from_tray(app, sent);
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
    put(app, &w, at, size);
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
    fn with_no_tray_click_yet_it_opens_in_the_bottom_right_corner() {
        assert_eq!(corner(AREA), (1920, 1036));
        assert_eq!(place(corner(AREA), 460, 300, AREA), (1460, 736));
    }

    #[test]
    fn a_tray_click_uses_the_point_the_tray_sends() {
        // The cursor read under XWayland on 2026-12-15, far from the tray.
        assert_eq!(
            tray_point((3850, 1066), Some((1909, 557))),
            Some((3850, 1066))
        );
    }

    #[test]
    fn a_tray_that_sends_no_point_falls_back_to_the_cursor() {
        assert_eq!(tray_point((0, 0), Some((1909, 557))), Some((1909, 557)));
        assert_eq!(tray_point((0, 0), None), None);
    }

    #[test]
    fn a_moved_popup_goes_back_to_its_place() {
        assert!(moves_back(Some((100, 200)), (640, 380), 0));
        assert!(moves_back(Some((100, 200)), (100, 203), 0));
    }

    #[test]
    fn a_popup_in_its_place_or_never_placed_stays() {
        // A pixel of rounding is not a move.
        assert!(!moves_back(Some((100, 200)), (101, 199), 0));
        assert!(!moves_back(None, (640, 380), 0));
    }

    #[test]
    fn moving_back_stops_after_its_limit() {
        assert!(moves_back(Some((100, 200)), (640, 380), MOVE_BACKS - 1));
        assert!(!moves_back(Some((100, 200)), (640, 380), MOVE_BACKS));
    }

    #[test]
    fn the_click_that_took_the_focus_does_not_reopen_the_popup() {
        assert!(opens(None));
        assert!(!opens(Some(Duration::from_millis(50))));
        assert!(opens(Some(Duration::from_secs(2))));
    }
}
