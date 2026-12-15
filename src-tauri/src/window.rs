//! The main window: showing and hiding it.

use tauri::{AppHandle, Manager};

use crate::log;

/// Show the window and bring it to the front.
pub fn show(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let steps = [
            ("show", w.show()),
            ("unminimize", w.unminimize()),
            ("focus", w.set_focus()),
        ];
        for (step, result) in steps {
            if let Err(e) = result {
                log::warn(&format!("could not {step} the window: {e}"));
            }
        }
    }
}

/// Hide the window when it is shown, show it when it is hidden.
pub fn toggle(app: &AppHandle) {
    let Some(w) = app.get_webview_window("main") else {
        return;
    };
    if w.is_visible().unwrap_or(false) {
        if let Err(e) = w.hide() {
            log::warn(&format!("could not hide the window: {e}"));
        }
    } else {
        show(app);
    }
}
