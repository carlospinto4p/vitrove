// Prevents an extra console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Run through XWayland: under Wayland itself the popup can neither open
    // beside the tray icon nor stay off the taskbar (src/window.rs). Set
    // before GTK starts, and only when no backend was chosen.
    #[cfg(target_os = "linux")]
    if std::env::var_os("GDK_BACKEND").is_none() {
        std::env::set_var("GDK_BACKEND", "x11");
    }
    vitrove_lib::run()
}
