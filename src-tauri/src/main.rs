// Prevents an extra console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Run through XWayland: under Wayland itself the popup can neither open
    // beside the tray icon nor stay off the taskbar (src/window.rs). Set
    // before GTK starts, and only when no backend was chosen.
    //
    // Under XWayland with an NVIDIA card, WebKit's DMA-BUF renderer cannot
    // make its buffers ("Failed to create GBM buffer") and the popup stays
    // blank, as it did on 2026-12-15. Turning that renderer off fixes it.
    #[cfg(target_os = "linux")]
    if std::env::var_os("GDK_BACKEND").is_none() {
        std::env::set_var("GDK_BACKEND", "x11");
        if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
            std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
        }
    }
    vitrove_lib::run()
}
