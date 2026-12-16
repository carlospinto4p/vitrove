mod diskstats;
mod gpu;
mod history;
mod log;
mod programs;
mod sampler;
mod tray;
mod window;

use tauri::{AppHandle, Manager, State, WindowEvent};

use sampler::{Shared, Snapshot};

/// Whether the app starts in the tray with its popup closed. The
/// start-at-login entry passes `--hidden`; any other start opens the popup.
fn starts_hidden(args: impl IntoIterator<Item = String>) -> bool {
    args.into_iter().skip(1).any(|a| a == "--hidden")
}

/// What the popup shows: the last reading, with the history before it.
#[tauri::command]
fn snapshot(shared: State<'_, Shared>) -> Snapshot {
    shared.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// The page's content is `height` logical pixels tall: make the popup so.
#[tauri::command]
fn fit(app: AppHandle, height: f64) {
    window::fit(&app, height);
}

/// Hide the popup because of `why`, such as Escape or the mouse leaving it.
#[tauri::command]
fn hide(app: AppHandle, why: String) {
    log::info(&format!("hiding the popup: {why}"));
    window::hide(&app);
}

pub fn run() {
    tauri::Builder::default()
        // Must be the first plugin. A second launch exits at once and hands
        // its arguments to the running app, which opens its popup unless the
        // launch was the start-at-login one.
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            if !starts_hidden(args) {
                window::show(app);
            }
        }))
        .manage(Shared::default())
        .manage(window::Popup::default())
        .invoke_handler(tauri::generate_handler![snapshot, fit, hide])
        .setup(|app| {
            let handle = app.handle();
            let tray = tray::start(handle);
            let has_tray = tray.is_some();
            let shared = app.state::<Shared>().inner().clone();
            sampler::start(shared, move |snap| {
                if let (Some(t), Some(p)) = (&tray, snap.history.last()) {
                    let text = tray::tip(p, snap.mem_total);
                    t.update(|tray| tray.set_tip(text));
                }
            });
            #[cfg(target_os = "linux")]
            window::watch_mouse(handle);
            // The popup is created hidden (tauri.conf.json), so a start with
            // --hidden never flashes it. Without a tray icon there would be
            // no way to reach a hidden popup, so it opens anyway.
            if !starts_hidden(std::env::args()) || !has_tray {
                window::show(handle);
            }
            Ok(())
        })
        // Closing the popup (Alt+F4) hides it, as does a click anywhere else;
        // the app keeps running in the tray. Moved anywhere, it goes back
        // beside the tray icon.
        .on_window_event(|w, event| match event {
            WindowEvent::CloseRequested { api, .. } => {
                window::hide(w.app_handle());
                api.prevent_close();
            }
            WindowEvent::Focused(false) => window::hide_on_focus_loss(w.app_handle()),
            WindowEvent::Moved(p) => window::keep_place(w.app_handle(), *p),
            _ => {}
        })
        .run(tauri::generate_context!())
        .expect("error while running vitrove");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_hidden_only_with_the_hidden_flag() {
        let args = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert!(starts_hidden(args(&["vitrove", "--hidden"])));
        assert!(!starts_hidden(args(&["vitrove"])));
        // The program path itself is never read as the flag.
        assert!(!starts_hidden(args(&["--hidden"])));
    }
}
