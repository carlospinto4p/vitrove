mod diskstats;
mod gpu;
mod history;
mod log;
mod programs;
mod sampler;
mod tray;
mod window;

use tauri::{Manager, State, WindowEvent};

use sampler::{Shared, Snapshot};

/// Whether the app starts in the tray with its window closed. The
/// start-at-login entry passes `--hidden`; any other start opens the window.
fn starts_hidden(args: impl IntoIterator<Item = String>) -> bool {
    args.into_iter().skip(1).any(|a| a == "--hidden")
}

/// What the window shows: the last reading, with the history before it.
#[tauri::command]
fn snapshot(shared: State<'_, Shared>) -> Snapshot {
    shared.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

pub fn run() {
    tauri::Builder::default()
        // Must be the first plugin. A second launch exits at once and hands
        // its arguments to the running app, which opens its window unless the
        // launch was the start-at-login one.
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            if !starts_hidden(args) {
                window::show(app);
            }
        }))
        .manage(Shared::default())
        .invoke_handler(tauri::generate_handler![snapshot])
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
            // The window is created hidden (tauri.conf.json), so a start with
            // --hidden never flashes it. Without a tray icon there would be
            // no way to reach a hidden window, so it opens anyway.
            if !starts_hidden(std::env::args()) || !has_tray {
                window::show(handle);
            }
            Ok(())
        })
        // Closing the window hides it; the app keeps running in the tray.
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                if let Err(e) = window.hide() {
                    log::warn(&format!("could not hide the window: {e}"));
                }
                api.prevent_close();
            }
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
